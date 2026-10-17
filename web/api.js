// Fetch wrappers for the local JSON API. Every error body is {"error": "..."}.

export class ApiError extends Error {
  constructor(status, message) {
    super(message);
    this.status = status;
  }
}

async function request(method, path, body) {
  const init = { method, headers: {} };
  if (body !== undefined) {
    init.headers["content-type"] = "application/json";
    init.body = JSON.stringify(body);
  }
  let res;
  try {
    res = await fetch(path, init);
  } catch {
    throw new ApiError(0, "Can't reach the training app. Is it still running?");
  }
  let data = null;
  try {
    data = await res.json();
  } catch {
    // Non-JSON body; fall through with null.
  }
  if (!res.ok) {
    throw new ApiError(res.status, (data && data.error) || `request failed (${res.status})`);
  }
  return data;
}

const seg = encodeURIComponent;
const lessonPath = (id, key) => `/api/lessons/${seg(id)}/${seg(key)}`;

export const theme = () => request("GET", "/api/theme");
// `tz` is minutes east of UTC, so streaks count the learner's own days.
export const progress = (tz) => request("GET", `/api/progress?tz=${encodeURIComponent(tz)}`);
export const getLearner = () => request("GET", "/api/learner");
export const createLearner = (name) => request("POST", "/api/learner", { name });
export const modules = () => request("GET", "/api/modules");
export const loadErrors = () => request("GET", "/api/load-errors");
export const moduleDetail = (id) => request("GET", `/api/modules/${seg(id)}`);
export const lesson = (id, key) => request("GET", lessonPath(id, key));

export const readFile = (id, key, name) =>
  request("GET", `${lessonPath(id, key)}/files/${name.split("/").map(seg).join("/")}`);
export const writeFile = (id, key, name, content) =>
  request("PUT", `${lessonPath(id, key)}/files/${name.split("/").map(seg).join("/")}`, { content });

// `answer` is sent only for answer lessons; other lessons check their working copy.
export const check = (id, key, answer) =>
  request("POST", `${lessonPath(id, key)}/check`, answer === undefined ? undefined : { answer });
// Runs the lesson's `[run]` command on the saved working copy; records no progress.
export const run = (id, key) => request("POST", `${lessonPath(id, key)}/run`);
// Show answer: returns {files: [{name, content}]} and records a `revealed` event.
export const solution = (id, key) => request("POST", `${lessonPath(id, key)}/solution`);
// The learner opened the hint: recorded so a later pass earns half XP.
export const hint = (id, key) => request("POST", `${lessonPath(id, key)}/hint`);
export const reset = (id, key) => request("POST", `${lessonPath(id, key)}/reset`);
export const previewCheck = (id, key) => request("POST", `${lessonPath(id, key)}/preview-check`);

export const ptyUrl = (id, key) => {
  const scheme = location.protocol === "https:" ? "wss:" : "ws:";
  return `${scheme}//${location.host}/api/pty/${seg(id)}/${seg(key)}`;
};
