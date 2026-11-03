// The course catalogue as the learner meets it: modules, lessons in order, and
// each lesson's reference solution. Pure file reading, no browser or server.
import fs from "node:fs";
import path from "node:path";
import { parseAnswersToml, parseTopLevel } from "./toml_answers.mjs";

// Chapter/lesson/module folders: subdirectories, `_`/`.` hidden, sorted by name
// (mirrors `sorted_subdirs`, src/module.rs).
function sortedSubdirs(dir) {
  return fs
    .readdirSync(dir, { withFileTypes: true })
    .filter((e) => e.isDirectory() && !e.name.startsWith("_") && !e.name.startsWith("."))
    .map((e) => e.name)
    .sort();
}

// Modules under `modulesDir`, from each module.toml `id`, sorted by id.
export function listModules(modulesDir) {
  const out = [];
  for (const name of sortedSubdirs(modulesDir)) {
    const dir = path.join(modulesDir, name);
    const file = path.join(dir, "module.toml");
    if (!fs.existsSync(file)) continue;
    const { id } = parseTopLevel(fs.readFileSync(file, "utf8"));
    if (typeof id !== "string") throw new Error(`${file}: no id`);
    out.push({ id, dir });
  }
  return out.sort((a, b) => (a.id < b.id ? -1 : a.id > b.id ? 1 : 0));
}

// The `+++`-fenced front matter of a lesson file (src/frontmatter.rs).
function frontMatter(file) {
  const lines = fs.readFileSync(file, "utf8").split("\n").map((l) => l.replace(/\r$/, ""));
  if (lines[0] !== "+++") throw new Error(`${file}: missing opening +++ fence`);
  const end = lines.indexOf("+++", 1);
  if (end < 0) throw new Error(`${file}: front matter has no closing +++ fence`);
  const text = lines.slice(1, end).join("\n");
  return { ...parseTopLevel(text), check: checkTable(text) };
}

// The check's `type` and its own time limit in seconds, as src/check/mod.rs
// reads it: `timeout_secs`, else python 15 and others 5. A `criteria` check
// runs its items one after another, so its limit is theirs summed. Only
// these keys are read, line by line, so other values needn't parse.
const DEFAULT_SECS = { python: 15 };
function checkTable(text) {
  // Each table: its header and its lines up to the next header.
  const tables = [];
  for (const line of text.split("\n")) {
    const h = /^\s*(\[\[?[^\]]+\]\]?)\s*$/.exec(line);
    if (h) tables.push({ head: h[1].replace(/\s+/g, ""), lines: [] });
    else if (tables.length) tables[tables.length - 1].lines.push(line);
  }
  const keys = (t) => {
    const body = t.lines.join("\n");
    const type = /^\s*type\s*=\s*["']([^"']+)["']/m.exec(body);
    const secs = /^\s*timeout_secs\s*=\s*(\d+)/m.exec(body);
    return { type: type ? type[1] : null, secs: secs ? Number(secs[1]) : null };
  };
  const check = tables.find((t) => t.head === "[check]");
  if (!check) return { type: null, timeoutSecs: null };
  const { type, secs } = keys(check);
  const choice = type === "choice" ? choiceItems(tables) : null;
  const own = (k) => k.secs ?? DEFAULT_SECS[k.type] ?? 5;
  if (type === "criteria") {
    // Each item's check is its `[check.items.check]` table.
    const items = tables.filter((t) => t.head === "[check.items.check]").map(keys);
    return { type, timeoutSecs: items.reduce((n, k) => n + own(k), 0) || 5 };
  }
  return { type, timeoutSecs: own({ type, secs }), ...(choice ?? {}) };
}

// A choice check's items from its tables: each `[[check.items]]` starts one,
// each `[[check.items.options]]` under it is the next letter (a, b, c, ...),
// and `correct = true` marks the right ones. The key is the correct letters,
// sorted and comma-joined, as the server stores a pick.
function choiceItems(tables) {
  const items = [];
  for (const t of tables) {
    if (t.head === "[[check.items]]") items.push({ options: 0, correct: [], optional: /^\s*optional\s*=\s*true\b/m.test(t.lines.join("\n")) });
    else if (t.head === "[[check.items.options]]" && items.length) {
      const item = items[items.length - 1];
      const letter = "abcdefgh"[item.options++];
      if (/^\s*correct\s*=\s*true\b/m.test(t.lines.join("\n"))) item.correct.push(letter);
    }
  }
  return { choiceCounts: items.map((i) => i.options), choiceKeys: items.map((i) => i.correct.sort().join(",")), choiceOptional: items.map((i) => i.optional) };
}

// Lessons in learner order: chapters, then lessons, each sorted by folder name.
export function listLessons(moduleDir) {
  const out = [];
  for (const chapterDir of sortedSubdirs(moduleDir)) {
    if (chapterDir === "solutions") continue; // not a chapter, though it has no `_`
    const chapter = path.join(moduleDir, chapterDir);
    for (const lessonDir of sortedSubdirs(chapter)) {
      const file = path.join(chapter, lessonDir, "lesson.md");
      if (!fs.existsSync(file)) continue;
      const fm = frontMatter(file);
      out.push({
        chapterDir,
        lessonDir,
        key: fm.key,
        workArea: fm.work_area,
        editable: Array.isArray(fm.editable) ? fm.editable : [],
        checkType: fm.check.type,
        checkTimeoutSecs: fm.check.timeoutSecs,
        choiceCounts: fm.check.choiceCounts ?? null,
        choiceKeys: fm.check.choiceKeys ?? null,
        choiceOptional: fm.check.choiceOptional ?? null,
      });
    }
  }
  return out;
}

// Every file under `dir` as {relative/posix/path: text}, skipping `.removed`.
function readTree(dir, rel = "", files = {}) {
  for (const e of fs.readdirSync(path.join(dir, rel), { withFileTypes: true })) {
    const r = rel ? `${rel}/${e.name}` : e.name;
    if (e.isDirectory()) readTree(dir, r, files);
    else if (e.isFile() && r !== ".removed") files[r] = fs.readFileSync(path.join(dir, r), "utf8");
  }
  return files;
}

// Content lines of a list file (`.removed`, a modes list), trimmed, without
// blank lines and `#` comments; [] when there is no such file.
function listLines(file) {
  if (!fs.existsSync(file)) return [];
  return fs
    .readFileSync(file, "utf8")
    .split("\n")
    .map((l) => l.trim())
    .filter((l) => l && !l.startsWith("#"));
}

// A lesson's reference solution: the typed answer, the answer boxes, or the
// files overlay (with its `.removed` paths and the file modes its
// `solutions/<chapter>/<lesson>.modes` list sets, as [{mode, path}]); else
// `none` and why. A task that only changes modes has a list and no folder.
export function readSolution(moduleDir, chapterDir, lessonDir, lesson) {
  // A choice lesson has no solution file: its key is in the front matter.
  if (lesson?.checkType === "choice") return { kind: "choice", list: lesson.choiceKeys };
  const sol = path.join(moduleDir, "solutions", chapterDir, lessonDir);
  const modes = listLines(path.join(moduleDir, "solutions", chapterDir, `${lessonDir}.modes`)).map((l) => {
    const [mode, ...rest] = l.split(/\s+/);
    return { mode, path: rest.join(" ") };
  });
  if (!fs.existsSync(sol) || !fs.statSync(sol).isDirectory()) {
    return modes.length ? { kind: "files", files: {}, removed: [], modes } : { kind: "none", reason: "no solution" };
  }
  const answers = path.join(sol, "answers.toml");
  if (fs.existsSync(answers)) return { kind: "answers", list: parseAnswersToml(fs.readFileSync(answers, "utf8")) };
  const answer = path.join(sol, "answer.txt");
  if (fs.existsSync(answer)) return { kind: "answer", text: fs.readFileSync(answer, "utf8").trim() };
  const files = readTree(sol);
  const removed = listLines(path.join(sol, ".removed"));
  if (!Object.keys(files).length && !removed.length && !modes.length) return { kind: "none", reason: "empty solution" };
  return { kind: "files", files, removed, modes };
}
