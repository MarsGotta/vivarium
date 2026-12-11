// What the design tests of the AI flows compare: the same small signature read from an artboard and from the app.
// Each runs in the page (so it is passed as source), and none depends on how wide the container is.

/** An alert or a card: its heading, tone, words and the buttons with their variant and size. */
export function cardSignature(root) {
  const read = (node, name) => node[name] ?? node.getAttribute(name);
  const buttons = [...root.querySelectorAll('ki-button')];
  const clone = root.cloneNode(true);
  for (const node of clone.querySelectorAll('ki-button, [hidden]')) node.remove();
  const style = (node) => {
    const computed = getComputedStyle(node);
    return [computed.fontSize, computed.color];
  };
  return {
    heading: read(root, 'heading') ?? null,
    tone: read(root, 'tone') ?? null,
    words: clone.textContent.replace(/\s+/g, ' ').trim(),
    buttons: buttons.map((button) => [button.textContent.trim(), read(button, 'variant'), read(button, 'size')]),
    style: style(root),
  };
}

/** A menu: its items with the word at the end (count or shortcut) and whether the item is dangerous. */
export function menuSignature(items) {
  return Array.from(items).map((item) => ({
    label: [...item.childNodes].filter((node) => node.nodeType === 3 || !node.matches?.('.vv-mi-key, .vv-mi-check, ki-icon')).map((node) => node.textContent).join('').trim(),
    key: item.querySelector?.('.vv-mi-key')?.textContent.trim() ?? item.shortcut ?? '',
    danger: item.classList?.contains('vv-mi-danger') || item.tone === 'danger',
  }));
}
