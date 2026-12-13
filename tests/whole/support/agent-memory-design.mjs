// What the design tests of «Por revisar» compare: small signatures read from an artboard and from the app.
// Each runs in the page (so it is passed as source) and none depends on how wide the container is.

/** A card of the tray: its box, chips, title, labels, blocks, notes and buttons. `map` names the pieces of the drawing and of the app. */
export function cardSignature(root, map) {
  const pick = (node, keys) => keys.map((key) => getComputedStyle(node)[key]);
  const norm = (text) => text.replace(/\s+/g, ' ').trim().replace(/\d+/g, 'N');
  const read = (node, name) => node[name] ?? node.getAttribute(name);
  const all = (selector) => [...root.querySelectorAll(selector)];
  const title = root.querySelector(map.title);
  const field = root.querySelector('ki-textarea');
  const actions = root.querySelector(map.actions);
  return {
    box: pick(root, ['display', 'rowGap', 'paddingTop', 'paddingLeft', 'borderTopWidth', 'borderTopLeftRadius', 'backgroundColor', 'borderTopColor']),
    chips: all('ki-badge').map((badge) => [norm(badge.textContent), read(badge, 'size'), read(badge, 'tone') ?? 'neutral']),
    title: title ? [norm(title.textContent), ...pick(title, ['fontSize', 'fontWeight', 'color'])] : null,
    labels: all(map.label).map((label) => [norm(label.textContent), ...pick(label, ['fontSize', 'color'])]),
    blocks: all(map.block).map((block) => [norm(block.textContent), ...pick(block, ['paddingTop', 'backgroundColor', 'color', 'borderTopLeftRadius', 'whiteSpace'])]),
    notes: all('.vv-meta').map((note) => [norm(note.textContent), ...pick(note, ['fontSize', 'color'])]),
    field: field ? [read(field, 'label'), String(read(field, 'rows')), read(field, 'value')] : null,
    buttons: all('ki-button').map((button) => [norm(button.textContent), read(button, 'variant'), read(button, 'size')]),
    actions: actions ? pick(actions, ['display', 'flexWrap', 'columnGap', 'marginTop']) : null,
  };
}

/** The two rows of the memory panel that lead to the tray and prepare the team, with the line that explains the second. */
export function teamSignature(root) {
  const pick = (node, keys) => keys.map((key) => getComputedStyle(node)[key]);
  const norm = (text) => text.replace(/\s+/g, ' ').trim().replace(/(una|dos|tres) cosas?/, 'N cosas');
  const read = (node, name) => node[name] ?? node.getAttribute(name);
  const rowOf = (name) => {
    const row = [...root.querySelectorAll('.mp-piece, .piece')].find((item) => item.querySelector('.mp-name, .name')?.textContent.trim() === name);
    const label = row.querySelector('.mp-name, .name');
    const meta = row.querySelector('.vv-meta');
    return {
      box: pick(row, ['display', 'alignItems', 'justifyContent', 'columnGap']),
      name: [norm(label.textContent), ...pick(label, ['fontSize', 'fontWeight', 'color'])],
      meta: meta ? [norm(meta.textContent), ...pick(meta, ['fontSize', 'color'])] : null,
      buttons: [...row.querySelectorAll('ki-button')].map((button) => [norm(button.textContent), read(button, 'variant'), read(button, 'size')]),
    };
  };
  const about = [...root.querySelectorAll('.vv-meta')].find((item) => item.textContent.includes('AGENTS.md'));
  return {
    tray: rowOf('Por revisar'),
    prepare: rowOf('Preparar el equipo'),
    about: [norm(about.textContent), ...pick(about, ['fontSize', 'color'])],
  };
}

/** The calm offer: its box, its sentence and its two buttons. */
export function offerSignature(root) {
  const pick = (node, keys) => keys.map((key) => getComputedStyle(node)[key]);
  const read = (node, name) => node[name] ?? node.getAttribute(name);
  const sentence = root.querySelector('span');
  return {
    box: pick(root, ['display', 'flexDirection', 'rowGap', 'paddingTop', 'paddingLeft', 'borderTopWidth', 'borderTopLeftRadius', 'backgroundColor', 'borderTopColor', 'fontSize']),
    sentence: [sentence.textContent.replace(/\s+/g, ' ').trim().replace(/(una|dos|tres) cosas?/, 'N cosas'), ...pick(sentence, ['color'])],
    buttons: [...root.querySelectorAll('ki-button')].map((button) => [button.textContent.trim(), read(button, 'variant'), read(button, 'size')]),
  };
}

/** The group of a root's menu that says how the root goes to the team: its label and its radio items. */
export function contextGroup(menu) {
  const pick = (node, keys) => keys.map((key) => getComputedStyle(node)[key]);
  const label = [...menu.querySelectorAll('.vv-menu-label')].find((item) => item.textContent.trim() === 'Contexto del equipo');
  const items = [...menu.querySelectorAll('[role="menuitemradio"]')];
  return {
    label: [label.textContent.trim(), ...pick(label, ['fontSize', 'color'])],
    items: items.map((item) => [
      [...item.childNodes].filter((node) => node.nodeType === 3).map((node) => node.data).join('').trim(),
      item.querySelector('.vv-mi-key')?.textContent.trim(),
      item.getAttribute('aria-checked'),
      ...pick(item, ['fontSize', 'color', 'paddingTop', 'columnGap']),
    ]),
    checked: items.map((item) => Boolean(item.querySelector('.vv-mi-check ki-icon'))),
  };
}
