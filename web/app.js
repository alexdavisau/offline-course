// Hash router and views: first run, library, module, lesson, progress.
// Safety rule: only the server's lesson `html` and `hint_html` go through
// innerHTML; every other string (titles, names, failures, file contents) is set as text.

import * as api from "./api.js";
import { openTerminal } from "./terminal.js";

const view = document.getElementById("view");
const learnerLabel = document.getElementById("learner");

let learner; // undefined = not yet asked; null = first run
let seq = 0; // bumps on every navigation so slow views never render stale
let leaveHooks = [];

// ---------- DOM helpers ----------

/** Builds an element. String children become text nodes, never markup. */
function h(tag, attrs = {}, ...children) {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (v === undefined || v === null || v === false) continue;
    if (k.startsWith("on")) el.addEventListener(k.slice(2), v);
    else if (k === "class") el.className = v;
    else el.setAttribute(k, v === true ? "" : v);
  }
  for (const c of children.flat()) {
    if (c === undefined || c === null || c === false) continue;
    el.append(c instanceof Node ? c : document.createTextNode(String(c)));
  }
  return el;
}

const enc = encodeURIComponent;
const lessonHref = (id, key) => `#/l/${enc(id)}/${enc(key)}`;
const moduleHref = (id) => `#/m/${enc(id)}`;

function progressBar(done, total) {
  const pct = total ? Math.round((done / total) * 100) : 0;
  const fill = h("span");
  fill.style.width = `${pct}%`;
  return h(
    "div",
    { class: "bar", role: "progressbar", "aria-valuemin": 0, "aria-valuemax": total, "aria-valuenow": done },
    fill,
  );
}

/** Marks a chapter-ending project lesson (design §3.7). */
function projectBadge() {
  return h("span", { class: "badge project" }, "Project");
}

function errorBox(err) {
  return h("p", { class: "error", role: "alert" }, err.message || String(err));
}

/** Lesson links can only go to the web or within the page; no script URLs. */
function neuterLinks(root) {
  for (const a of root.querySelectorAll("a[href]")) {
    const href = a.getAttribute("href");
    if (href.startsWith("#")) continue;
    let url;
    try {
      url = new URL(href, location.href);
    } catch {
      a.removeAttribute("href");
      continue;
    }
    if (!["http:", "https:", "mailto:"].includes(url.protocol)) a.removeAttribute("href");
    else a.setAttribute("rel", "noopener noreferrer");
  }
}

// ---------- routing ----------

function onLeave(fn) {
  leaveHooks.push(fn);
}

function parseHash() {
  const raw = location.hash.slice(1) || "/";
  const q = raw.indexOf("?");
  const path = q < 0 ? raw : raw.slice(0, q);
  const params = new URLSearchParams(q < 0 ? "" : raw.slice(q + 1));
  const parts = path.split("/").filter(Boolean).map(decodeURIComponent);
  return { parts, params };
}

function setNav(name) {
  for (const a of document.querySelectorAll("[data-nav]")) {
    a.classList.toggle("active", a.dataset.nav === name);
  }
}

async function route() {
  for (const fn of leaveHooks.splice(0)) fn();
  const token = ++seq;
  const live = () => token === seq;
  const show = (...nodes) => {
    if (live()) view.replaceChildren(...nodes);
  };

  try {
    if (learner === undefined) {
      try {
        learner = await api.getLearner();
      } catch (e) {
        if (e.status !== 404) throw e;
        learner = null;
      }
    }
    learnerLabel.textContent = learner ? `Learner: ${learner.name}` : "";
    if (!learner) {
      setNav(null);
      return show(firstRun());
    }

    const { parts, params } = parseHash();
    if (parts.length === 0) {
      setNav("library");
      show(await library());
    } else if (parts[0] === "m" && parts.length === 2) {
      setNav("library");
      show(await moduleView(parts[1]));
    } else if (parts[0] === "l" && parts.length === 3) {
      setNav("library");
      const node = await lessonView(parts[1], parts[2], params.get("preview") === "1", live);
      show(node);
    } else if (parts[0] === "progress" && parts.length === 1) {
      setNav("progress");
      show(await progressView());
    } else {
      setNav(null);
      show(h("section", { class: "page" }, h("h1", {}, "Page not found"), h("p", {}, h("a", { href: "#/" }, "Back to the library"))));
    }
  } catch (e) {
    if (e.status === 401) {
      // The learner vanished (e.g. a fresh data dir): ask again.
      learner = undefined;
      if (live()) return route();
      return;
    }
    show(h("section", { class: "page" }, errorBox(e)));
  }
}

// ---------- first run ----------

function firstRun() {
  const input = h("input", { id: "name", name: "name", autocomplete: "name", required: true, maxlength: 80 });
  const msg = h("p", { class: "error", role: "alert", hidden: true });
  const button = h("button", { type: "submit", class: "primary" }, "Start learning");
  const form = h(
    "form",
    {
      class: "first-run",
      onsubmit: async (ev) => {
        ev.preventDefault();
        const name = input.value.trim();
        if (!name) return;
        button.disabled = true;
        try {
          learner = await api.createLearner(name);
          route(); // carry on to whatever page was asked for
        } catch (e) {
          if (e.status === 409) {
            learner = undefined;
            return route();
          }
          msg.textContent = e.message;
          msg.hidden = false;
          button.disabled = false;
        }
      },
    },
    h("h1", {}, "Welcome"),
    h("label", { for: "name" }, "What's your name?"),
    input,
    button,
    msg,
  );
  queueMicrotask(() => input.focus());
  return h("section", { class: "page narrow" }, form);
}

// ---------- library ----------

async function library() {
  const [mods, errors] = await Promise.all([api.modules(), api.loadErrors()]);
  const page = h("section", { class: "page" }, h("h1", {}, "Library"));

  if (errors.length) {
    page.append(
      h(
        "div",
        { class: "banner", role: "status" },
        h("strong", {}, errors.length === 1 ? "1 problem loading modules:" : `${errors.length} problems loading modules:`),
        h("ul", {}, errors.map((e) => h("li", {}, h("code", {}, e)))),
      ),
    );
  }
  if (!mods.length) {
    page.append(h("p", { class: "muted" }, "No modules installed yet."));
    return page;
  }

  const cards = h("div", { class: "cards" });
  for (const m of mods) {
    const started = m.done > 0;
    const finished = m.total > 0 && m.done >= m.total;
    const go = h(
      "button",
      {
        class: "primary",
        onclick: async () => {
          go.disabled = true;
          try {
            const detail = await api.moduleDetail(m.id);
            const next = detail.chapters.flatMap((c) => c.lessons).find((l) => !l.done);
            location.hash = next ? lessonHref(m.id, next.key) : moduleHref(m.id);
          } catch (e) {
            card.append(errorBox(e));
            go.disabled = false;
          }
        },
      },
      finished ? "Review" : started ? "Continue" : "Start",
    );
    const card = h(
      "article",
      { class: "card", "data-module": m.id },
      h("h2", {}, h("a", { href: moduleHref(m.id) }, m.title)),
      h("p", { class: "meta" }, `${m.kind} · ${m.total} ${m.total === 1 ? "lesson" : "lessons"}`),
      m.summary ? h("p", {}, m.summary) : null,
      m.requires && m.requires.length ? h("p", { class: "meta" }, `Needs: ${m.requires.join(", ")}`) : null,
      h("div", { class: "card-foot" }, progressBar(m.done, m.total), h("span", { class: "count" }, `${m.done}/${m.total}`), go),
    );
    cards.append(card);
  }
  page.append(cards);
  return page;
}

// ---------- module ----------

async function moduleView(id) {
  const m = await api.moduleDetail(id);
  const page = h("section", { class: "page" }, h("p", { class: "crumbs" }, h("a", { href: "#/" }, "Library"), " › ", m.title), h("h1", {}, m.title));
  for (const c of m.chapters) {
    page.append(
      h("h2", {}, c.title),
      h(
        "ol",
        { class: "lessons" },
        c.lessons.map((l) =>
          h(
            "li",
            { class: l.done ? "done" : "" },
            h("span", { class: "tick", "aria-label": l.done ? "done" : "not done" }, l.done ? "✓" : ""),
            h("a", { href: lessonHref(id, l.key) }, l.title),
            l.project ? projectBadge() : null,
          ),
        ),
      ),
    );
  }
  return page;
}

// ---------- progress ----------

async function progressView() {
  const mods = await api.modules();
  const page = h("section", { class: "page" }, h("h1", {}, "My progress"), h("p", { class: "muted" }, `Learner: ${learner.name}`));
  const list = h("ul", { class: "progress-list" });
  for (const m of mods) {
    list.append(
      h(
        "li",
        {},
        h("a", { href: moduleHref(m.id) }, m.title),
        progressBar(m.done, m.total),
        h("span", { class: "count" }, `${m.done}/${m.total}`),
      ),
    );
  }
  page.append(mods.length ? list : h("p", { class: "muted" }, "No modules installed yet."));
  return page;
}

// ---------- lesson ----------

function renderOutcome(box, out, heading) {
  box.replaceChildren();
  box.hidden = false;
  box.className = `outcome ${out.passed ? "pass" : "fail"}`;
  box.append(h("p", { class: "verdict" }, heading || (out.passed ? "✓ Passed" : "✗ Not yet")));
  if (out.criteria && out.criteria.length) {
    box.append(
      h(
        "ul",
        { class: "criteria" },
        out.criteria.map((c) =>
          h(
            "li",
            { class: c.passed ? "pass" : "fail" },
            h("span", { class: "tick" }, c.passed ? "✓" : "✗"),
            c.name,
            c.failures.length ? h("ul", { class: "failures" }, c.failures.map((f) => h("li", {}, f))) : null,
          ),
        ),
      ),
    );
  }
  // With criteria, each failure is already listed under its criterion; the
  // top-level list repeats them (prefixed), so show it only without criteria.
  if (!out.criteria && out.failures && out.failures.length) {
    box.append(h("ul", { class: "failures" }, out.failures.map((f) => h("li", {}, f))));
  }
}

/** Shows a Run result. Output is set as text, never markup. */
function renderRun(box, out) {
  box.replaceChildren();
  box.hidden = false;
  box.append(h("p", { class: "run-title" }, "Output"));
  const quiet = !out.stdout && !out.stderr;
  if (out.stdout) box.append(h("pre", { class: "run-stdout" }, out.stdout));
  if (out.stderr) box.append(h("pre", { class: "run-stderr" }, out.stderr));
  if (quiet) box.append(h("p", { class: "muted run-empty" }, "(nothing was printed)"));
  if (out.truncated) box.append(h("p", { class: "run-exit" }, "Output was cut off after 1 MiB."));
  if (out.timed_out) box.append(h("p", { class: "run-exit" }, "Stopped: it ran for too long. Is there an infinite loop?"));
  else if (out.exit_code !== 0) {
    const code = out.exit_code === null ? "it was stopped" : `exit code ${out.exit_code}`;
    box.append(h("p", { class: "run-exit" }, `The program ended with an error (${code}).`));
  }
}

// Editor highlighting comes from the editable file's extension alone; the
// framework knows nothing about subjects beyond this map.
const EDITOR_MODES = { py: "python", sql: "text/x-sql", rs: "rust", lua: "lua", toml: "toml", md: "markdown" };

function editorMode(file) {
  const dot = file.lastIndexOf(".");
  const ext = dot > file.lastIndexOf("/") ? file.slice(dot + 1).toLowerCase() : "";
  return EDITOR_MODES[ext] || "text/plain";
}

/** The right-hand panel. Each kind returns hooks the lesson screen drives. */
function workArea(kind, id, key, l, ctx) {
  const panel = h("div", { class: "work" });
  const none = {
    panel,
    answer: () => undefined,
    beforeCheck: async () => {},
    afterReset: async () => {},
    setBusy: () => {},
    dispose: () => {},
  };

  if (kind === "answer") {
    const input = h("input", {
      id: "answer",
      class: "answer",
      autocomplete: "off",
      spellcheck: false,
      onkeydown: (ev) => {
        if (ev.key === "Enter") {
          ev.preventDefault();
          ctx.runCheck();
        }
      },
    });
    panel.append(h("label", { for: "answer" }, "Your answer"), input, h("p", { class: "muted" }, "Press Enter to check."));
    queueMicrotask(() => input.focus());
    return { ...none, answer: () => input.value, afterReset: async () => (input.value = "") };
  }

  if (kind === "editor") {
    const file = l.editable[0];
    if (!file) {
      panel.append(h("p", { class: "error" }, "This lesson has no editable file."));
      return none;
    }
    const state = h("span", { class: "muted save-state" });
    const host = h("div", { class: "editor" });
    // Tab indents; Escape then Tab leaves, so keyboard users are never trapped.
    let leaving = false;
    let loading = true; // no content yet: nothing to save, nothing to edit
    let busy = false; // a lesson request is in flight
    let refocus = false; // the editor had focus when the request started
    const save = async () => {
      if (loading) return;
      await api.writeFile(id, key, file, cm.getValue());
      state.textContent = "Saved";
    };
    const saveNow = () => save().catch((e) => ctx.showError(e));
    const cm = CodeMirror(host, {
      value: "",
      mode: editorMode(file),
      theme: "app",
      lineNumbers: true,
      indentUnit: 4,
      tabSize: 4,
      indentWithTabs: false,
      smartIndent: true,
      matchBrackets: true,
      inputStyle: "contenteditable", // a real editable region for screen readers
      spellcheck: false,
      autocorrect: false,
      autocapitalize: false,
      readOnly: "nocursor",
      extraKeys: {
        Tab: (ed) => ed.execCommand(ed.somethingSelected() ? "indentMore" : "insertSoftTab"),
        "Shift-Tab": "indentLess",
        "Ctrl-S": saveNow,
        "Cmd-S": saveNow,
      },
    });
    const input = cm.getInputField();
    input.setAttribute("aria-label", file);
    input.setAttribute("aria-describedby", "editor-hint");
    // Runs before CodeMirror's own key handling. After Escape, a Tab (or
    // Shift-Tab) is left to the browser, which moves focus out of the editor.
    cm.on("keydown", (_ed, ev) => {
      if (["Shift", "Control", "Alt", "Meta"].includes(ev.key)) return; // Shift-Tab presses Shift first
      const wasLeaving = leaving;
      leaving = ev.key === "Escape";
      if (ev.key === "Tab" && wasLeaving && !ev.ctrlKey && !ev.metaKey && !ev.altKey) ev.codemirrorIgnore = true;
    });
    cm.on("change", (_ed, change) => {
      if (change.origin !== "setValue") state.textContent = "Unsaved changes";
    });
    const lock = () => cm.setOption("readOnly", loading || busy ? "nocursor" : false);
    // CodeMirror measures its box: refresh once the panel is shown and on every resize.
    const resized = new ResizeObserver(() => cm.refresh());
    resized.observe(host);
    const hint = h("p", { class: "muted editor-hint", id: "editor-hint" });
    hint.textContent = "Tab inserts spaces · Esc then Tab to leave the editor";
    const load = async () => {
      loading = true;
      lock();
      const f = await api.readFile(id, key, file);
      cm.setValue(f.content);
      cm.clearHistory(); // undo must not step back past the loaded file
      loading = false;
      lock();
      state.textContent = "";
    };
    // Ctrl-S anywhere on the lesson page; inside the editor extraKeys handles
    // it and prevents the default, so it is not saved twice.
    const onKey = (ev) => {
      if (ev.defaultPrevented) return;
      if ((ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === "s") {
        ev.preventDefault();
        saveNow();
      }
    };
    document.addEventListener("keydown", onKey);
    panel.append(h("div", { class: "work-head" }, h("code", {}, file), state), host, hint);
    load().catch((e) => ctx.showError(e));
    return {
      ...none,
      beforeCheck: save,
      afterReset: load,
      setBusy: (on) => {
        // Read-only "nocursor" drops focus; give it back when the request ends.
        if (on) refocus = cm.hasFocus();
        busy = on;
        lock();
        if (!on && refocus) cm.focus();
      },
      dispose: () => {
        document.removeEventListener("keydown", onKey);
        resized.disconnect();
      },
    };
  }

  if (kind === "terminal" || kind === "neovim") {
    const what = kind === "neovim" ? "Neovim" : "The terminal";
    const host = h("div", { class: "term" });
    const notice = h("div", { class: "notice", hidden: true });
    panel.append(host, notice);
    let session = null;
    const open = () => {
      if (session) session.dispose();
      host.replaceChildren();
      notice.hidden = true;
      session = openTerminal(host, api.ptyUrl(id, key), () => {
        notice.replaceChildren(
          h("span", {}, `${what} closed — press Check, or reopen`),
          h("button", { onclick: open }, "Reopen"),
        );
        notice.hidden = false;
      });
    };
    // Open once the panel is in the document so fit() can measure it.
    requestAnimationFrame(() => {
      if (ctx.live()) open();
    });
    return {
      ...none,
      afterReset: async () => open(),
      dispose: () => session && session.dispose(),
    };
  }

  panel.append(h("p", { class: "muted" }, "This work area isn't available in this version yet."));
  return none;
}

async function lessonView(id, key, preview, live) {
  const [l, m] = await Promise.all([api.lesson(id, key), api.moduleDetail(id)]);
  // Navigated away meanwhile: open no session and bind no keys for a stale view.
  if (!live()) return null;
  const flat = m.chapters.flatMap((c) => c.lessons.map((x) => ({ ...x, chapter: c.title })));
  const idx = flat.findIndex((x) => x.key === key);
  const here = flat[idx];
  const next = idx >= 0 ? flat[idx + 1] : undefined;

  const content = h("div", { class: "lesson-body" });
  content.innerHTML = l.html; // server-rendered and escaped; see api.rs `lesson`
  neuterLinks(content);
  const title = content.querySelector("h1");
  if (l.project && title) title.append(" ", projectBadge());

  const status = h("p", { class: "status", role: "status" });
  const result = h("div", { class: "outcome", hidden: true });
  const previewResult = h("div", { class: "outcome", hidden: true });
  const nextBox = h("div", { class: "next", hidden: true });
  const checkBtn = h("button", { class: "primary", onclick: () => runCheck() }, "Check");
  const resetBtn = h("button", { onclick: () => runReset() }, "Reset");
  const canRun = l.run && l.work_area === "editor";
  const runBtn = canRun ? h("button", { class: "run", onclick: () => runRun() }, "Run") : null;
  const runOutput = h("div", { class: "run-output", "aria-live": "polite", hidden: true });

  // Hint: only when the lesson has one; toggles into view below the text.
  const hintBox = h("div", { class: "hint-box", id: "lesson-hint", hidden: true });
  let hintBtn = null;
  if (l.hint_html) {
    hintBox.innerHTML = l.hint_html; // server-rendered and escaped, like `html`
    neuterLinks(hintBox);
    hintBtn = h("button", { class: "hint", "aria-expanded": "false", "aria-controls": "lesson-hint", onclick: () => toggleHint() }, "Hint");
  }
  const toggleHint = () => {
    hintBox.hidden = !hintBox.hidden;
    hintBtn.setAttribute("aria-expanded", String(!hintBox.hidden));
    hintBtn.textContent = hintBox.hidden ? "Hint" : "Hide hint";
  };

  // Show answer: offered after the first failed Check; read-only, never touches the editor.
  const answerBtn = h("button", { class: "show-answer", hidden: true, onclick: () => showAnswer() }, "Show answer");
  const answerBox = h("div", { class: "solution", hidden: true });
  let revealed = false; // the answer is on screen; don't offer it again until Reset
  const previewBtn = preview ? h("button", { class: "preview", onclick: () => runPreview() }, "Run check against solution") : null;

  const showError = (e) => {
    if (e.status === 401) {
      learner = undefined;
      route();
      return;
    }
    status.replaceChildren(errorBox(e));
  };
  const ctx = { live, showError, runCheck: () => runCheck() };
  const wa = workArea(l.work_area, id, key, l, ctx);
  const busy = (on) => {
    for (const b of [runBtn, checkBtn, resetBtn, hintBtn, answerBtn, previewBtn]) if (b) b.disabled = on;
    wa.setBusy(on);
  };
  onLeave(() => wa.dispose());

  async function runCheck() {
    if (checkBtn.disabled) return;
    // An empty answer isn't an attempt: say so here, so it never counts as
    // the failed Check that offers Show answer.
    const typed = wa.answer();
    if (typed !== undefined && !typed.trim()) {
      status.textContent = "Type an answer first.";
      return;
    }
    busy(true);
    status.textContent = "Checking…";
    try {
      await wa.beforeCheck();
      const out = await api.check(id, key, typed);
      status.textContent = "";
      renderOutcome(result, out);
      nextBox.hidden = !out.passed;
      if (!out.passed && !revealed) answerBtn.hidden = false;
    } catch (e) {
      showError(e);
    } finally {
      busy(false);
    }
  }

  async function runRun() {
    if (!runBtn || runBtn.disabled) return;
    busy(true);
    status.textContent = "Running…";
    try {
      await wa.beforeCheck();
      const out = await api.run(id, key);
      status.textContent = "";
      renderRun(runOutput, out);
    } catch (e) {
      showError(e);
    } finally {
      busy(false);
    }
  }

  async function showAnswer() {
    const ask = hintBtn
      ? "Try the hint first?\n\nPress OK to show the answer anyway, or Cancel to keep trying."
      : "Show the answer?\n\nPress OK to show it, or Cancel to keep trying.";
    if (!confirm(ask)) return;
    busy(true);
    try {
      const sol = await api.solution(id, key);
      answerBox.replaceChildren(
        h("p", { class: "solution-title" }, "Answer (read-only — your work is unchanged)"),
        ...sol.files.flatMap((f) => [h("p", { class: "solution-name" }, h("code", {}, f.name)), h("pre", {}, f.content)]),
      );
      answerBox.hidden = false;
      answerBtn.hidden = true;
      revealed = true;
    } catch (e) {
      showError(e);
    } finally {
      busy(false);
    }
  }

  async function runReset() {
    if (!confirm("Reset this lesson to its starting files? Your changes will be lost.")) return;
    busy(true);
    try {
      await api.reset(id, key);
      await wa.afterReset();
      result.hidden = true;
      runOutput.hidden = true;
      answerBox.hidden = true;
      answerBox.replaceChildren();
      revealed = false;
      nextBox.hidden = true;
      status.textContent = "Lesson reset.";
    } catch (e) {
      showError(e);
    } finally {
      busy(false);
    }
  }

  async function runPreview() {
    busy(true);
    try {
      const out = await api.previewCheck(id, key);
      renderOutcome(previewResult, out, out.passed ? "✓ Solution passes" : "✗ Solution fails");
    } catch (e) {
      showError(e);
    } finally {
      busy(false);
    }
  }

  nextBox.append(
    next
      ? h("a", { class: "button primary", href: lessonHref(id, next.key) }, `Next lesson: ${next.title} →`)
      : h("a", { class: "button primary", href: moduleHref(id) }, "Module complete — back to the module"),
  );

  const crumbs = h(
    "p",
    { class: "crumbs" },
    h("a", { href: "#/" }, "Library"),
    " › ",
    h("a", { href: moduleHref(id) }, m.title),
    here ? ` › ${here.chapter}` : "",
    idx >= 0 ? h("span", { class: "muted" }, ` · lesson ${idx + 1} of ${flat.length}`) : null,
  );

  const left = h(
    "div",
    { class: "lesson-text" },
    crumbs,
    content,
    h("div", { class: "actions" }, runBtn, checkBtn, resetBtn, hintBtn, answerBtn, previewBtn),
    hintBox,
    status,
    // Only check outcomes are announced; navigation is not.
    h("div", { class: "outcome-region", "aria-live": "polite" }, result),
    nextBox,
    h("div", { class: "outcome-region", "aria-live": "polite" }, previewResult),
  );
  if (canRun) wa.panel.append(runOutput);
  wa.panel.append(answerBox);
  return h("section", { class: `lesson work-${l.work_area}` }, left, wa.panel);
}

window.addEventListener("hashchange", route);
route();
