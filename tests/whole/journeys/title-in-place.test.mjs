// The title of a part and of a root is changed where it stands (polish after the author's test): a click or Enter turns it
// into a field, Enter or leaving it saves, Esc takes it back, and an empty title is refused calmly. It is the tree's own
// «Renombrar»: the same file line, and the tree, the trail and the tabs follow at once. A root's empty name is refused; a part's
// empty title, with Enter, gives it its type's own name back (polish 5).
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { mentionSpace, openMentionApp } from '../support/mentions.mjs';
import { PART_2 } from '../support/paths.mjs';
import { ROSE, inRenameSpace } from '../support/roots-rename-and-groups.mjs';
import { openRoot } from '../support/roots.mjs';
import { bytes, frontMatterFields, removeSpace, splitBranch, text } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

/** The title of the page, whether it is the field or the heading, and the quiet message under it. */
const titleOf = (browser) => browser.execute(() => {
  const title = [...document.querySelectorAll('main h1')].find((h1) => h1.getClientRects().length && h1.closest('vv-editable-title'));
  const field = title?.querySelector('input');
  return {
    editing: Boolean(field), text: field ? field.value : title?.textContent.trim() ?? null,
    focused: Boolean(field) && document.activeElement === field,
    message: document.querySelector('vv-editable-title p[role="status"]')?.textContent.trim() ?? null,
  };
});

const open = (browser) => browser.execute(() => document.querySelector('main vv-editable-title h1 button').click());

const typeTitle = (browser, value) => browser.execute((value) => {
  const field = document.querySelector('main vv-editable-title input');
  field.value = value;
  field.dispatchEvent(new InputEvent('input', { bubbles: true, data: value }));
}, value);

const press = (browser, key) => browser.execute((key) => document.querySelector('main vv-editable-title input').dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true })), key);

const leave = (browser) => browser.execute(() => document.querySelector('main vv-editable-title input').blur());

const rowLabels = async (browser) => (await page(browser, 'rows')).map((row) => row.label);

const trailEnd = (browser) => browser.execute(() => [...document.querySelectorAll('header .trail .level')].map((level) => level.textContent.trim()).join(' / '));

const nameOf = (space) => frontMatterFields(splitBranch(bytes(space, PART_2)).frontMatter)['x-vivarium-name'];

test('polish-3 · a part is renamed from its header: Enter saves, Esc and leaving it empty change nothing, leaving the field saves, Enter on an empty title gives back the type\'s own name, and the tree and the trail follow', async () => {
  const space = mentionSpace();
  const app = await openMentionApp(space);
  try {
    const { browser } = app;
    const prose = splitBranch(bytes(space, PART_2)).body;
    assert.deepEqual(await titleOf(browser), { editing: false, text: 'Parte (II)', focused: false, message: null });

    await open(browser);
    assert.deepEqual(await eventually(() => titleOf(browser), (title) => title.editing && title.focused, { message: 'the title as a field with the caret in it' }), { editing: true, text: '', focused: true, message: null });
    await typeTitle(browser, 'Esto no se guarda');
    await press(browser, 'Escape');
    assert.deepEqual(await eventually(() => titleOf(browser), (title) => !title.editing), { editing: false, text: 'Parte (II)', focused: false, message: null }, 'Esc leaves the title as it was');
    assert.equal(nameOf(space), undefined, 'and writes nothing');

    await open(browser);
    await eventually(() => titleOf(browser), (title) => title.editing);
    await typeTitle(browser, 'El último ferry');
    await press(browser, 'Enter');
    await eventually(() => titleOf(browser), (title) => !title.editing && title.text.endsWith('El último ferry'), { message: 'the new title in the header' });
    assert.equal(nameOf(space), 'El último ferry', 'the file says what the tree\'s «Renombrar» writes');
    assert.equal(splitBranch(bytes(space, PART_2)).body, prose, 'the prose keeps its bytes');
    assert.ok((await rowLabels(browser)).some((label) => label.includes('El último ferry')), `the tree shows it: ${(await rowLabels(browser)).join(' | ')}`);
    assert.match(await trailEnd(browser), /El último ferry/, 'and so does the trail');

    await open(browser);
    await eventually(() => titleOf(browser), (title) => title.editing);
    await typeTitle(browser, '   ');
    await leave(browser);
    assert.ok((await eventually(() => titleOf(browser), (title) => !title.editing)).text.endsWith('El último ferry'), 'leaving it empty puts the title back');
    assert.equal(nameOf(space), 'El último ferry', 'and writes nothing');

    await open(browser);
    await eventually(() => titleOf(browser), (title) => title.editing);
    assert.equal((await titleOf(browser)).text, 'El último ferry', 'the field starts with the title the author gave');
    await typeTitle(browser, 'La última barca');
    await leave(browser);
    await eventually(() => nameOf(space), (name) => name === 'La última barca', { message: 'leaving the field saves the title' });
    await eventually(() => rowLabels(browser), (labels) => labels.some((label) => label.includes('La última barca')), { message: 'the tree follows' });

    // Polish 5 (title-in-place-clear): emptying the title and pressing Enter gives the part its type's own name back, as «Renombrar» with an empty field does.
    await open(browser);
    await eventually(() => titleOf(browser), (title) => title.editing);
    await typeTitle(browser, '   ');
    await press(browser, 'Enter');
    await eventually(() => titleOf(browser), (title) => !title.editing && title.text === 'Parte (II)', { message: 'the type\'s own name back in the header' });
    await eventually(() => nameOf(space), (name) => name === undefined, { message: 'the part keeps no name of its own' });
    assert.equal(splitBranch(bytes(space, PART_2)).body, prose, 'the prose keeps its bytes');
    assert.ok((await rowLabels(browser)).some((label) => label === 'Parte (II)'), 'the tree says it again');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('polish-3 · a root is renamed from its page with the tree\'s own rename, and an empty name is refused', () => inRenameSpace(async (browser, space) => {
  await openRoot(browser, 'Rose');
  await open(browser);
  await eventually(() => titleOf(browser), (title) => title.editing && title.focused, { message: 'the name of the root as a field' });
  assert.equal((await titleOf(browser)).text, 'Rose');
  await typeTitle(browser, '');
  await press(browser, 'Enter');
  assert.match((await eventually(() => titleOf(browser), (title) => title.message !== null)).message, /no puede quedarse vacío/);
  await typeTitle(browser, 'Clara Whitfield');
  await press(browser, 'Enter');
  await eventually(() => titleOf(browser), (title) => !title.editing && title.text === 'Clara Whitfield', { message: 'the new name on the page' });
  const source = text(space, ROSE);
  assert.match(source, /title: "Clara Whitfield"/, 'the file has the new name');
  assert.match(source, /x-vivarium-former-names: \["Rose"\]/, 'and keeps the old one, as the tree\'s rename does');
  await eventually(() => page(browser, 'shownText', 'navigator'), (shown) => shown.includes('Clara Whitfield'), { message: 'the tree of roots shows the new name' });
}));
