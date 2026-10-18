// An xterm.js terminal bridged to a lesson's PTY over WebSocket.
// Protocol: binary frames carry bytes both ways; the client sends text
// {"resize":{"cols","rows"}}; the server sends text {"exited":code} then closes.

/* global Terminal, FitAddon */

const encoder = new TextEncoder();

/**
 * Opens a terminal in `container` connected to `url`.
 * `onExit(code)` runs when the program exits or the connection drops
 * (code is null for a drop). Returns `{ dispose }`.
 */
/** The terminal sits on the theme's ground in its text colour. */
function themeFromTokens() {
  const styles = getComputedStyle(document.documentElement);
  const token = (n) => styles.getPropertyValue(n).trim();
  return {
    background: token("--ground"),
    foreground: token("--text"),
    cursor: token("--text"),
    cursorAccent: token("--ground"),
    selectionBackground: token("--raised"),
    selectionForeground: token("--text"),
  };
}

export function openTerminal(container, url, onExit) {
  const styles = getComputedStyle(document.documentElement);
  const term = new Terminal({
    cursorBlink: true,
    fontFamily: styles.getPropertyValue("--font-mono").trim() || "monospace",
    fontSize: 14,
    theme: themeFromTokens(),
  });
  // A "both" theme swaps tokens with the OS scheme: follow it live.
  const scheme = window.matchMedia("(prefers-color-scheme: dark)");
  const rethemed = () => {
    term.options.theme = themeFromTokens();
  };
  scheme.addEventListener("change", rethemed);
  const fit = new FitAddon.FitAddon();
  term.loadAddon(fit);
  term.open(container);

  const ws = new WebSocket(url);
  ws.binaryType = "arraybuffer";
  let finished = false;

  const finish = (code) => {
    if (finished) return;
    finished = true;
    onExit(code);
  };

  const sendSize = () => {
    if (ws.readyState === WebSocket.OPEN) {
      ws.send(JSON.stringify({ resize: { cols: term.cols, rows: term.rows } }));
    }
  };

  const refit = () => {
    // fit() throws if the container has no size yet (e.g. while hidden).
    try {
      fit.fit();
    } catch {
      return;
    }
    sendSize();
  };

  ws.addEventListener("open", () => {
    refit();
    term.focus();
  });
  ws.addEventListener("message", (ev) => {
    if (typeof ev.data === "string") {
      let msg;
      try {
        msg = JSON.parse(ev.data);
      } catch {
        return;
      }
      if (msg && "exited" in msg) finish(msg.exited);
    } else {
      term.write(new Uint8Array(ev.data));
    }
  });
  ws.addEventListener("close", () => finish(null));

  const input = term.onData((data) => {
    if (ws.readyState === WebSocket.OPEN) ws.send(encoder.encode(data));
  });
  const binary = term.onBinary((data) => {
    if (ws.readyState !== WebSocket.OPEN) return;
    const bytes = Uint8Array.from(data, (c) => c.charCodeAt(0) & 0xff);
    ws.send(bytes);
  });

  const observer = new ResizeObserver(() => refit());
  observer.observe(container);

  return {
    dispose() {
      finished = true;
      scheme.removeEventListener("change", rethemed);
      observer.disconnect();
      input.dispose();
      binary.dispose();
      if (ws.readyState === WebSocket.CONNECTING || ws.readyState === WebSocket.OPEN) ws.close();
      term.dispose();
    },
  };
}
