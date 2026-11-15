// A small stand-in DOM shared by the view tests (Plan 2g, ruling B7).
// Importing this installs globalThis.Node and globalThis.document.

class FakeNode {}
export class FakeText extends FakeNode {
  constructor(t) {
    super();
    this.text = String(t);
  }
  get textContent() {
    return this.text;
  }
}
export class FakeEl extends FakeNode {
  constructor(tag) {
    super();
    this.tag = tag.toLowerCase();
    this.children = [];
    this.attrs = {};
    this.listeners = {};
    this.style = {};
    this.className = "";
    this.disabled = false;
    this.hidden = false;
    this.value = "";
  }
  // A test may put its own stand-in in place.
  set classList(v) {
    this._classList = v;
  }
  get classList() {
    if (this._classList) return this._classList;
    const el = this;
    const list = () => el.className.split(/\s+/).filter(Boolean);
    return {
      add: (...cs) => (el.className = [...new Set([...list(), ...cs])].join(" ")),
      remove: (...cs) => (el.className = list().filter((c) => !cs.includes(c)).join(" ")),
      contains: (c) => list().includes(c),
      toggle: (c, on) => {
        const want = on === undefined ? !list().includes(c) : on;
        if (want) el.classList.add(c);
        else el.classList.remove(c);
        return want;
      },
    };
  }
  setAttribute(k, v) {
    this.attrs[k] = String(v);
    if (k === "value") this.value = String(v);
  }
  getAttribute(k) {
    return k in this.attrs ? this.attrs[k] : null;
  }
  focus() {}
  removeAttribute(k) {
    delete this.attrs[k];
  }
  addEventListener(type, fn) {
    (this.listeners[type] ||= []).push(fn);
  }
  fire(type) {
    for (const fn of this.listeners[type] || []) fn({ target: this, preventDefault() {} });
  }
  append(...xs) {
    for (const x of xs) this.children.push(x instanceof FakeNode ? x : new FakeText(x));
  }
  replaceChildren(...xs) {
    this.children = [];
    this.append(...xs);
  }
  get textContent() {
    return this.children.map((c) => c.textContent).join("");
  }
  set textContent(t) {
    this.children = [new FakeText(t)];
  }
}
globalThis.Node = FakeNode;
globalThis.document = {
  createElement: (t) => new FakeEl(t),
  createElementNS: (_ns, t) => new FakeEl(t),
  createTextNode: (t) => new FakeText(t),
};


export function walk(n, out = []) {
  out.push(n);
  for (const c of n.children || []) walk(c, out);
  return out;
}
