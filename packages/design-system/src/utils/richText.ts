export type RichTextCommand =
  | "paragraph"
  | "h2"
  | "h3"
  | "bold"
  | "italic"
  | "underline"
  | "strike"
  | "highlight"
  | "code"
  | "bulletList"
  | "orderedList"
  | "blockquote"
  | "hr"
  | "link"
  | "unlink"
  | "undo"
  | "redo"
  | "clear";

export interface RichTextActiveFormats {
  block: "p" | "h2" | "h3" | "blockquote";
  bold: boolean;
  italic: boolean;
  underline: boolean;
  strike: boolean;
  highlight: boolean;
  code: boolean;
  bulletList: boolean;
  orderedList: boolean;
  link: boolean;
}

export function createEmptyFormats(): RichTextActiveFormats {
  return {
    block: "p",
    bold: false,
    italic: false,
    underline: false,
    strike: false,
    highlight: false,
    code: false,
    bulletList: false,
    orderedList: false,
    link: false,
  };
}

const ALLOWED_TAGS = new Set([
  "p",
  "br",
  "div",
  "b",
  "strong",
  "i",
  "em",
  "u",
  "s",
  "strike",
  "del",
  "h2",
  "h3",
  "ul",
  "ol",
  "li",
  "blockquote",
  "code",
  "mark",
  "hr",
  "a",
]);

const DROP_ENTIRELY_TAGS = new Set([
  "script",
  "style",
  "iframe",
  "object",
  "embed",
  "svg",
  "form",
  "noscript",
  "template",
]);

const SAFE_HREF_RE = /^(https?:\/\/|mailto:)/i;
const HTML_TAG_RE = /<\/?[a-z][\s\S]*>/i;

function escapeHtml(text: string): string {
  return text
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

function plainTextToHtml(raw: string): string {
  const normalized = raw.replace(/\r\n/g, "\n");
  if (!normalized.trim()) return "";
  const paragraphs = normalized.split(/\n{2,}/);
  return paragraphs
    .map((p) => `<p>${escapeHtml(p).replace(/\n/g, "<br>")}</p>`)
    .join("");
}

function sanitizeDomNode(node: Node, outDoc: Document): Node | null {
  if (node.nodeType === 3 /* TEXT_NODE */) {
    return outDoc.createTextNode(node.textContent ?? "");
  }
  if (node.nodeType !== 1 /* ELEMENT_NODE */) {
    return null;
  }

  const el = node as Element;
  const tag = el.tagName.toLowerCase();

  if (DROP_ENTIRELY_TAGS.has(tag)) {
    return null;
  }

  const fragOrChildren = (): DocumentFragment => {
    const frag = outDoc.createDocumentFragment();
    for (const child of Array.from(el.childNodes)) {
      const sanitizedChild = sanitizeDomNode(child, outDoc);
      if (sanitizedChild) frag.appendChild(sanitizedChild);
    }
    return frag;
  };

  if (!ALLOWED_TAGS.has(tag)) {
    return fragOrChildren();
  }

  if (tag === "br" || tag === "hr") {
    return outDoc.createElement(tag);
  }

  if (tag === "a") {
    const rawHref = (el.getAttribute("href") ?? "").trim();
    if (!SAFE_HREF_RE.test(rawHref)) {
      return fragOrChildren();
    }
    const cleanLink = outDoc.createElement("a");
    cleanLink.setAttribute("href", rawHref);
    cleanLink.setAttribute("target", "_blank");
    cleanLink.setAttribute("rel", "noopener noreferrer");
    cleanLink.appendChild(fragOrChildren());
    return cleanLink;
  }

  const cleanTag = tag === "div" ? "p" : tag;
  const cleanEl = outDoc.createElement(cleanTag);
  cleanEl.appendChild(fragOrChildren());
  return cleanEl;
}

export function sanitizeRichText(raw: string | null | undefined): string {
  if (!raw) return "";
  const trimmed = raw.trim();
  if (!trimmed) return "";

  if (!HTML_TAG_RE.test(raw)) {
    return plainTextToHtml(raw);
  }

  if (typeof DOMParser === "undefined" || typeof document === "undefined") {
    return plainTextToHtml(raw.replace(/<[^>]+>/g, ""));
  }

  const parser = new DOMParser();
  const parsed = parser.parseFromString(raw, "text/html");
  const container = document.createElement("div");

  for (const child of Array.from(parsed.body.childNodes)) {
    const safeNode = sanitizeDomNode(child, document);
    if (safeNode) container.appendChild(safeNode);
  }

  const html = container.innerHTML;
  const hasVisibleText = (container.textContent ?? "").replace(/\u00a0/g, "").trim().length > 0;
  const hasRule = /<hr\b/i.test(html);
  if (!hasVisibleText && !hasRule) {
    return "";
  }
  return html;
}

export function richTextToPlainText(raw: string | null | undefined): string {
  if (!raw) return "";
  if (!HTML_TAG_RE.test(raw)) {
    return raw.replace(/\s+/g, " ").trim();
  }
  if (typeof DOMParser !== "undefined") {
    const safe = sanitizeRichText(raw);
    if (!safe) return "";
    const parsed = new DOMParser().parseFromString(safe, "text/html");
    return (parsed.body.textContent ?? "")
      .replace(/\u00a0/g, " ")
      .replace(/\s+/g, " ")
      .trim();
  }
  return raw.replace(/<[^>]+>/g, " ").replace(/\s+/g, " ").trim();
}

export function isRichTextEmpty(raw: string | null | undefined): boolean {
  const safe = sanitizeRichText(raw);
  return safe.length === 0;
}
