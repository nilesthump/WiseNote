// Parse inside an inert template. Only copy report text and native formatting
// into the reader, never model-provided URLs, styles or executable content.
const formatting = new Set(
  "article section header footer main aside h1 h2 h3 h4 h5 h6 p div span blockquote ol ul li dl dt dd strong b em i u s small mark sub sup pre code kbd br hr table caption thead tbody tfoot tr th td details summary time".split(
    " ",
  ),
);
const omit = new Set(
  "title script style noscript iframe object embed template textarea xmp noembed noframes plaintext".split(
    " ",
  ),
);

function copyContent(source: ParentNode, target: Element) {
  for (const node of source.childNodes) {
    if (node.nodeType === Node.TEXT_NODE) {
      target.append(node.textContent ?? "");
      continue;
    }
    if (
      !(node instanceof Element) ||
      node.namespaceURI !== "http://www.w3.org/1999/xhtml" ||
      omit.has(node.localName)
    )
      continue;
    if (!formatting.has(node.localName)) {
      copyContent(node, target);
      continue;
    }
    const element = target.ownerDocument.createElement(node.localName);
    if (node.localName === "details" && node.hasAttribute("open")) {
      element.setAttribute("open", "");
    }
    copyContent(node, element);
    target.append(element);
  }
}

function foldSection(section: Element, label: string) {
  const details = document.createElement("details");
  details.open = true;
  const summary = document.createElement("summary");
  summary.textContent = label;
  details.append(summary);
  while (section.firstChild) details.append(section.firstChild);
  section.append(details);
}

export function reportDocument(html: string, label: string) {
  const input = document.createElement("template");
  input.innerHTML = html;
  const body = document.createElement("article");
  copyContent(input.content, body);
  // Some models return headings and paragraphs without disclosure controls.
  for (const section of body.querySelectorAll("section")) {
    if (section.closest("details") || section.querySelector("details"))
      continue;
    const heading = section.querySelector(":scope > :is(h1,h2,h3,h4,h5,h6)");
    if (!heading?.textContent) continue;
    const title = heading.textContent;
    heading.remove();
    foldSection(section, title);
  }
  if (!body.querySelector("details")) foldSection(body, label);
  return (
    '<!doctype html><meta charset="utf-8"><meta http-equiv="Content-Security-Policy" content="default-src &#39;none&#39;; base-uri &#39;none&#39;; form-action &#39;none&#39;">' +
    body.outerHTML
  );
}
