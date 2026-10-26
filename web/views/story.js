// The story player (Adventure_Design §2): a brief, then one scene at a time,
// its choices and the "What you know" notebook; a fatal ending explains
// itself and offers a way back; a good ending opens the final question,
// which is an ordinary answer check (the answer area built by lesson.js).
// Every scene, choice and fact comes from the server's story route, which
// replays the learner's path: nothing here decides what is visible.
// Safety rule: the server's `html` fields are markup (rendered and escaped
// there, set through `ctx.html`); everything else here is text.

import * as api from "../api.js";
import { h, formatNumber } from "../ui.js";
import { notebookItems, reviewLines, cutPath, present } from "./story_view.js";

const BACK = "Back one step";
const START_AGAIN = "Start again";
const SEALED = "The decision that sealed it";

/**
 * The story work area. `answer` is the answer area built for the final
 * question (lesson.js); it is mounted here only once the story has reached a
 * good ending, and its hooks (answer, baseSeq, beforeCheck ...) carry on as
 * they are. `ctx.story` has `setUnlocked(on)`, which lesson.js uses to show
 * and hide the Check, Hint and Show answer controls, and `passed()`.
 */
export function storyArea(panel, answer, id, key, l, ctx) {
  panel.classList.add("story-card");
  const phone = window.matchMedia("(max-width: 480px)");

  let path = []; // every scene id so far, as the server last said
  let last = null; // the server's latest answer
  let busy = false;
  let notebookOpen = !phone.matches;
  let note = ""; // a line above the scene: the story changed, or the path is lost
  let wasUnlocked = false;

  const briefBox = h("div", { class: "story-brief lesson-body" });
  const scene = h("div", { class: "story-scene", tabindex: "-1" });
  const notebook = h("section", { class: "notebook", "aria-labelledby": "notebook-title" });
  const finalBox = h("section", { class: "story-final", hidden: true });
  const reviewBox = h("section", { class: "story-review", hidden: true });
  const finalText = h("div", { class: "lesson-body story-final-text" });
  finalBox.append(h("h2", { class: "story-heading" }, "Final question"), finalText, answer.panel);
  if (l.brief_html) ctx.html(briefBox, l.brief_html);
  const live = h("div", { class: "story-live", "aria-live": "polite" }, scene);
  panel.append(briefBox, live, notebook, finalBox, reviewBox);

  const toggle = h("button", { type: "button", class: "notebook-toggle", onclick: () => {
    notebookOpen = !notebookOpen;
    drawNotebook();
  } });
  const list = h("ul", { class: "notebook-list" });
  const heading = h("h2", { class: "story-heading notebook-head", id: "notebook-title" });
  notebook.append(heading, list);
  const onPhone = () => drawNotebook();
  phone.addEventListener("change", onPhone);

  function drawNotebook() {
    const nb = notebookItems(last ? last.facts : []);
    // Only on a phone is the heading a toggle; wider it is a plain heading and the notebook is always open.
    if (phone.matches) {
      toggle.textContent = nb.label;
      toggle.setAttribute("aria-expanded", String(notebookOpen));
      if (heading.firstChild !== toggle) heading.replaceChildren(toggle);
    } else heading.replaceChildren(nb.label);
    notebook.dataset.open = String(notebookOpen);
    list.replaceChildren(...(nb.items.length ? nb.items.map((t) => h("li", {}, t)) : [h("li", { class: "muted" }, "Nothing yet.")]));
  }

  /** Posts a path (or nothing, for the saved one) and draws the answer. */
  async function go(next, { focus = false } = {}) {
    if (busy) return;
    busy = true;
    draw();
    try {
      const out = await api.story(id, key, next || []);
      if (!ctx.live()) return;
      path = out.path;
      last = out;
      note = out.truncated ? `The story changed, so you're back at step ${formatNumber(out.step)}.` : "";
    } catch (e) {
      // A paused event (423) shows the same message as a Check does; the story stays as it is.
      if (ctx.live()) ctx.showError(e);
    } finally {
      busy = false;
      if (ctx.live()) {
        draw();
        if (focus) {
          scene.focus({ preventScroll: true });
          scene.scrollIntoView({ block: "nearest" });
        }
      }
    }
  }

  const step = (to) => go([...path, to], { focus: true });
  const back = (n) => go(cutPath(path, n), { focus: true });
  // The server treats an empty path as "the saved one", so a restart names the first scene.
  const restart = () => go(["start"], { focus: true });

  function draw() {
    drawNotebook();
    if (!last) {
      scene.replaceChildren(h("p", { class: "muted", role: "status" }, busy ? "Loading the story…" : ""));
      return;
    }
    const out = last;
    const kids = [];
    if (note) kids.push(h("p", { class: "story-note", role: "status" }, note));
    const body = h("div", { class: "lesson-body story-text" });
    ctx.html(body, out.scene.html);
    kids.push(
      h(
        "div",
        { class: "story-step" },
        h("span", { class: "meta" }, `Step ${formatNumber(out.step)}`),
        out.step > 1 && !busy ? h("button", { type: "button", class: "text-button", onclick: () => back(out.step - 1) }, BACK) : null,
      ),
      body,
    );
    if (out.ending) kids.push(endingView(out));
    else {
      if (out.scene.question) kids.push(h("p", { class: "story-question" }, out.scene.question));
      // Only the choices the server sent: a hidden one leaves no trace.
      kids.push(
        h(
          "div",
          { class: "story-choices" },
          out.choices.map((c) => h("button", { type: "button", class: "outline story-choice", disabled: busy, onclick: () => step(c.to) }, c.text)),
        ),
      );
    }
    scene.replaceChildren(...kids);

    const unlocked = !!out.final_unlocked;
    // The final question comes with a good ending (the story route), or
    // with the lesson when the saved path already ends at one.
    const question = out.final_question_html || l.final_question_html;
    if (unlocked && !finalText.hasChildNodes() && question) ctx.html(finalText, question);
    finalBox.hidden = !unlocked;
    if (unlocked !== wasUnlocked) {
      wasUnlocked = unlocked;
      ctx.story.setUnlocked(unlocked);
    }
    drawReview();
  }

  function endingView(out) {
    const e = out.ending;
    if (e.kind === "good") return h("p", { class: "story-good", role: "status" }, "You found a way through.");
    const kids = [];
    if (e.decisive_step) kids.push(h("p", { class: "story-sealed" }, h("strong", {}, `${SEALED}: step ${formatNumber(e.decisive_step)}`)));
    if (e.better_html) {
      const better = h("div", { class: "lesson-body story-better" });
      ctx.html(better, e.better_html);
      kids.push(h("h3", { class: "story-better-head" }, "Better"), better);
    }
    const actions = [];
    if (e.decisive_step) actions.push(h("button", { type: "button", class: "primary", disabled: busy, onclick: () => back(e.decisive_step) }, `Go back to step ${formatNumber(e.decisive_step)}`));
    actions.push(h("button", { type: "button", class: "outline", disabled: busy, onclick: restart }, START_AGAIN));
    kids.push(h("div", { class: "story-actions" }, actions));
    return h("div", { class: "story-fatal" }, kids);
  }

  /** The path review: once the final answer has passed. */
  function drawReview() {
    const lines = last && last.final_unlocked && ctx.story.passed() ? reviewLines(last.review, last.path) : null;
    reviewBox.hidden = !lines;
    if (!lines) return;
    reviewBox.replaceChildren(
      ...present([
      h("h2", { class: "story-heading" }, "Your path"),
      h("p", { class: "story-summary" }, lines.summary),
      lines.verdict ? h("p", {}, lines.verdict) : null,
      lines.detours.length ? h("ul", { class: "story-detours" }, lines.detours.map((d) => h("li", {}, d))) : null,
      lines.best.length ? h("p", { class: "story-best" }, h("strong", {}, "Best path: "), lines.best.join(" → ")) : null,
      ]),
    );
  }

  draw();
  go(null);

  return {
    ...answer,
    panel,
    afterCheck: (out) => {
      answer.afterCheck(out);
      if (out && out.passed) drawReview();
    },
    setBusy: (on) => answer.setBusy(on),
    dispose: () => {
      phone.removeEventListener("change", onPhone);
      answer.dispose();
    },
  };
}
