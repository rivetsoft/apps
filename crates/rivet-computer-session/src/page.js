// What the browser tools run in a page, in a world of their own that the page's scripts can't
// see: reading the page as text with its links, buttons and fields numbered, and finding one
// by its number again. An element keeps its number for as long as the page is open.
(() => {
  if (globalThis.__rivet) return;
  const R = (globalThis.__rivet = { next: 1, ids: new WeakMap(), els: new Map() });
  const SKIP = new Set(["SCRIPT", "STYLE", "NOSCRIPT", "TEMPLATE", "HEAD", "SVG", "CANVAS", "IFRAME", "OBJECT", "EMBED", "VIDEO", "AUDIO", "MAP", "DATALIST"]);
  const ROLES = new Set(["button", "link", "tab", "menuitem", "option", "switch", "checkbox", "radio"]);
  const clean = (s) => (s || "").replace(/\s+/g, " ").trim();
  const cut = (s, n) => (s.length > n ? s.slice(0, n) + "…" : s);

  R.number = (el) => {
    let n = R.ids.get(el);
    if (!n) {
      n = R.next++;
      R.ids.set(el, n);
      R.els.set(n, new WeakRef(el));
    }
    return n;
  };
  R.get = (n) => {
    const ref = R.els.get(n);
    const el = ref && ref.deref();
    return el && el.isConnected ? el : null;
  };

  const name = (el) => {
    const labelled = el.getAttribute("aria-labelledby");
    const by = labelled && clean(labelled.split(/\s+/).map((id) => (document.getElementById(id) || {}).textContent || "").join(" "));
    // A label that wraps its field holds the field's own text too, a choice's options for one.
    let label = "";
    if (el.labels && el.labels.length) {
      const copy = el.labels[0].cloneNode(true);
      for (const inner of copy.querySelectorAll("select, textarea, input, button")) inner.remove();
      label = clean(copy.textContent);
    }
    return cut(clean(el.getAttribute("aria-label")) || by || label || clean(el.getAttribute("placeholder")) || clean(el.getAttribute("title")) || clean(el.getAttribute("name")) || "", 80);
  };

  const control = (el) => {
    const tag = el.tagName;
    const type = (el.getAttribute("type") || "").toLowerCase();
    if (tag === "INPUT" && type === "hidden") return "";
    const n = R.number(el);
    const off = el.disabled ? ", disabled" : "";
    const q = (s) => '"' + s + '"';
    if (tag === "BUTTON" || (tag === "INPUT" && ["submit", "button", "reset", "image"].includes(type))) {
      const text = cut(clean(tag === "BUTTON" ? el.innerText : el.value) || name(el) || (type === "submit" ? "Submit" : type === "reset" ? "Reset" : "button"), 80);
      return "[" + n + ": button " + q(text) + off + "]";
    }
    if (tag === "INPUT" && (type === "checkbox" || type === "radio")) return "[" + n + ": " + (type === "radio" ? "option " : "checkbox ") + q(name(el) || clean(el.value)) + (el.checked ? ", on" : ", off") + off + "]";
    if (tag === "INPUT" && type === "file") return "[" + n + ": file field " + q(name(el)) + off + "]";
    if (tag === "INPUT" && type === "password") return "[" + n + ": password field " + q(name(el)) + (el.value ? ", filled" : ", empty") + off + "]";
    if (tag === "SELECT") {
      const options = [...el.options].map((o) => clean(o.textContent));
      const held = [...el.selectedOptions].map((o) => clean(o.textContent)).join(", ");
      const shown = options.slice(0, 15).join(" | ") + (options.length > 15 ? " | and " + (options.length - 15) + " more" : "");
      return "[" + n + ": choice " + q(name(el)) + ", holds " + q(held) + "; options: " + shown + off + "]";
    }
    const value = cut(clean(el.value), 80);
    return "[" + n + ": " + (tag === "TEXTAREA" ? "text box " : "text field ") + q(name(el)) + (value ? ", holds " + q(value) : ", empty") + off + "]";
  };

  // The page as lines of text. Links and other things to click end in their number, [12];
  // fields and buttons are written out in brackets with theirs.
  R.read = () => {
    const out = [];
    let line = "";
    let said = 0;
    const flush = () => {
      const text = clean(line);
      if (text) out.push(text);
      line = "";
    };
    const walk = (node) => {
      if (node.nodeType === 3) {
        line += node.nodeValue;
        said += clean(node.nodeValue).length;
        return;
      }
      if (node.nodeType !== 1) return;
      const tag = node.tagName.toUpperCase();
      if (SKIP.has(tag) || node.hidden || node.getAttribute("aria-hidden") === "true") return;
      const style = getComputedStyle(node);
      if (style.display === "none" || style.visibility === "hidden" || style.visibility === "collapse") return;
      if (tag === "BR") return flush();
      if (tag === "HR") {
        flush();
        out.push("---");
        return;
      }
      if (tag === "IMG") {
        const alt = clean(node.getAttribute("alt"));
        if (alt) line += " (picture: " + cut(alt, 120) + ") ";
        said += alt.length;
        return;
      }
      if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT" || tag === "BUTTON") {
        line += " " + control(node) + " ";
        said += 1;
        return;
      }
      const block = !(style.display.startsWith("inline") || style.display === "contents");
      if (block) flush();
      const level = /^H[1-6]$/.test(tag) ? Number(tag[1]) : 0;
      if (level) line += "#".repeat(level) + " ";
      if (tag === "LI") line += "- ";
      const box = node.isContentEditable && !(node.parentElement && node.parentElement.isContentEditable);
      const clicks = (tag === "A" && node.hasAttribute("href")) || tag === "SUMMARY" || ROLES.has((node.getAttribute("role") || "").toLowerCase()) || node.hasAttribute("onclick");
      const before = said;
      for (const child of node.childNodes) walk(child);
      if (node.shadowRoot) for (const child of node.shadowRoot.childNodes) walk(child);
      if (box) {
        line += " [" + R.number(node) + ": text box " + '"' + name(node) + '"' + "] ";
      } else if (clicks) {
        if (said === before) line += cut(name(node) || (tag === "A" ? clean(node.pathname.split("/").filter(Boolean).pop() || node.hostname) : "") || "unnamed", 80);
        line += " [" + R.number(node) + "] ";
      }
      if (tag === "TD" || tag === "TH") line += " | ";
      if (block) flush();
    };
    if (document.body) walk(document.body);
    flush();
    return { title: document.title, url: location.href, text: out.join("\n") };
  };

  // Where an element is once it's scrolled into view, and what it is.
  R.at = (n) => {
    const el = R.get(n);
    if (!el) return { gone: true };
    el.scrollIntoView({ block: "center", inline: "center", behavior: "instant" });
    const r = el.getBoundingClientRect();
    const x = Math.min(Math.max(r.left + r.width / 2, 0), innerWidth - 1);
    const y = Math.min(Math.max(r.top + r.height / 2, 0), innerHeight - 1);
    const top = document.elementFromPoint(x, y);
    const reached = r.width > 0 && r.height > 0 && top && (top === el || el.contains(top) || top.contains(el));
    const tag = el.tagName.toUpperCase();
    const type = (el.getAttribute("type") || "").toLowerCase();
    const kind = tag === "SELECT" ? "choice" : tag === "TEXTAREA" || el.isContentEditable ? "text" : tag === "INPUT" ? (["checkbox", "radio"].includes(type) ? "check" : ["submit", "button", "reset", "image"].includes(type) ? "button" : type === "file" ? "file" : "text") : tag === "A" ? "link" : "button";
    return { x, y, reached: !!reached, kind, disabled: !!el.disabled, words: cut(clean(el.innerText || el.value || "") || name(el), 80), href: tag === "A" ? el.href : "", download: tag === "A" && el.hasAttribute("download") };
  };

  R.click = (n) => {
    const el = R.get(n);
    if (!el) return false;
    el.click();
    return true;
  };

  // Puts text in a field the way typing would, so the page's own scripts hear of it.
  R.fill = (n, text) => {
    const el = R.get(n);
    if (!el) return { gone: true };
    if (el.disabled || el.readOnly) return { error: "locked" };
    const tag = el.tagName.toUpperCase();
    const type = (el.getAttribute("type") || "").toLowerCase();
    const told = () => {
      el.dispatchEvent(new Event("input", { bubbles: true }));
      el.dispatchEvent(new Event("change", { bubbles: true }));
    };
    el.focus();
    if (tag === "SELECT") {
      const want = clean(text).toLowerCase();
      const option = [...el.options].find((o) => clean(o.textContent).toLowerCase() === want || o.value.toLowerCase() === want) || [...el.options].find((o) => clean(o.textContent).toLowerCase().includes(want));
      if (!option) return { error: "option", options: [...el.options].slice(0, 30).map((o) => clean(o.textContent)) };
      el.value = option.value;
      told();
      return { ok: true, held: clean(option.textContent) };
    }
    if (tag === "INPUT" && (type === "checkbox" || type === "radio")) {
      const on = /^(on|yes|true|1|checked)$/i.test(clean(text));
      if (el.checked !== on) el.click();
      return { ok: true, held: el.checked ? "on" : "off" };
    }
    if (tag === "INPUT" && type === "file") return { error: "file" };
    if (tag === "INPUT" || tag === "TEXTAREA") {
      const proto = tag === "INPUT" ? HTMLInputElement.prototype : HTMLTextAreaElement.prototype;
      Object.getOwnPropertyDescriptor(proto, "value").set.call(el, text);
      told();
      return { ok: true, password: type === "password" };
    }
    if (el.isContentEditable) {
      const range = document.createRange();
      range.selectNodeContents(el);
      const selection = getSelection();
      selection.removeAllRanges();
      selection.addRange(range);
      return { ok: true, insert: true };
    }
    return { error: "kind" };
  };

  // Sends the form a field is in, as its Submit button would. False when it's in no form.
  R.submit = (n) => {
    const el = R.get(n);
    if (!el || !el.form) return false;
    el.form.requestSubmit();
    return true;
  };
})();
