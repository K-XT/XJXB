export class StubNode {
  constructor(tag, attrs = {}, children = []) {
    this.nodeType = tag === "#comment" ? 8 : 1;
    this.tag = tag;
    this.attrs = { ...attrs };
    this.childNodes = [];
    this.parent = null;
    this.text = "";
    for (const child of children) this.append(child);
  }

  append(child) {
    child.parent = this;
    this.childNodes.push(child);
    return this;
  }

  remove() {
    if (!this.parent) return;
    const index = this.parent.childNodes.indexOf(this);
    if (index >= 0) this.parent.childNodes.splice(index, 1);
    this.parent = null;
  }

  getAttribute(name) {
    return Object.prototype.hasOwnProperty.call(this.attrs, name)
      ? this.attrs[name]
      : null;
  }

  setAttribute(name, value) {
    this.attrs[name] = String(value);
  }

  querySelectorAll(selector) {
    const out = [];
    const attrMatch = selector.match(/^\[([a-z-]+)\]$/i);
    const walk = (node) => {
      for (const child of node.childNodes) {
        if (child.nodeType !== 1) continue;
        if (attrMatch) {
          if (Object.prototype.hasOwnProperty.call(child.attrs, attrMatch[1])) {
            out.push(child);
          }
        } else if (child.tag === selector.toLowerCase()) {
          out.push(child);
        }
        walk(child);
      }
    };
    walk(this);
    return out;
  }

  get outerHTML() {
    if (this.nodeType === 8) return "<!--" + this.text + "-->";
    const attrs = Object.entries(this.attrs)
      .map(([key, value]) => (value === "" ? " " + key : " " + key + '="' + value + '"'))
      .join("");
    const inner = this.childNodes.map((child) => child.outerHTML).join("");
    return "<" + this.tag + attrs + ">" + inner + "</" + this.tag + ">";
  }
}

export function comment(text) {
  const node = new StubNode("#comment");
  node.text = text;
  return node;
}