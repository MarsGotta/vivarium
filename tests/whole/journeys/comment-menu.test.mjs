// gdd:commentmenu-1 commentmenu-2 commentlabels-1
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { fakeClaude, QUOTE, waitForText } from '../support/claude-review.mjs';
import { PART_2 } from '../support/paths.mjs';
import { DECISIONS, LEAVES, makeReviewSpace, openComments, reviewComment, seedComments } from '../support/review-comments.mjs';
import { bytes, removeSpace, splitBranch, text } from '../support/space.mjs';
import { eventually } from '../support/ui.mjs';

const leaves = (space) => JSON.parse(text(space, LEAVES)).comments;
const decisions = (space) => text(space, DECISIONS).trim().split('\n').map(JSON.parse);

async function withComments(run) {
  const space = makeReviewSpace();
  const fake = fakeClaude();
  const { body } = splitBranch(bytes(space, PART_2));
  const norm = reviewComment(body, QUOTE, { label: 'norma', proposal: null, rationale: 'Una nota de norma.' });
  const voice = reviewComment(body, 'El muelle', { label: 'voz', proposal: null, rationale: 'Una nota de voz.' });
  seedComments(space, [norm, voice]);
  let app;
  try {
    app = await launchApp(space, { env: fake.env });
    await openComments(app.browser);
    await waitForText(app.browser, 'Una nota de norma.', 'panel');
    await run({ browser: app.browser, space, norm, voice, prose: bytes(space, PART_2) });
  } finally {
    await app?.close();
    fake.close();
    removeSpace(space);
  }
}

/** Opens a card's menu and chooses an item by its value. */
async function chooseFromCard(browser, id, value) {
  await browser.execute((comment) => document.getElementById(`comment-more-${comment}`).shadowRoot.querySelector('button').click(), id);
  await eventually(() => browser.execute((comment, item) => {
    const menu = [...document.querySelectorAll('ki-menu')].find((candidate) => candidate.anchor === `comment-more-${comment}`);
    const entry = menu?.querySelector(`ki-menu-item[value="${item}"]`);
    const control = entry?.shadowRoot?.querySelector('[part~="item"]') ?? entry;
    if (!control) return false;
    control.click();
    return true;
  }, id, value), Boolean, { message: `the ${value} item of the card's menu` });
}

test('commentmenu-1 · a comment is closed as resolved, with no prose change, and the decision is logged', () =>
  withComments(async ({ browser, space, norm, prose }) => {
    await chooseFromCard(browser, norm.id, 'resolve');
    await eventually(() => leaves(space).find(({ id }) => id === norm.id).status, (status) => status === 'resolved', { message: 'the resolved status' });
    assert.deepEqual(bytes(space, PART_2), prose);
    assert.ok(decisions(space).some(({ kind, commentId }) => kind === 'resolveComment' && commentId === norm.id));
  }));

test('commentmenu-2 · deleting asks first, removes only the record and logs it', () =>
  withComments(async ({ browser, space, voice, prose }) => {
    await chooseFromCard(browser, voice.id, 'delete');
    await waitForText(browser, 'Tu texto no cambia.', 'panel');
    assert.equal(leaves(space).length, 2, 'nothing is deleted before the author confirms');
    assert.equal(await browser.execute(() => [...document.querySelectorAll('ki-dialog[open] ki-button')].find((button) => button.textContent.trim() === 'Borrar').getAttribute('tone')), 'danger');
    await browser.execute(() => [...document.querySelectorAll('ki-dialog[open] ki-button')].find((button) => button.textContent.trim() === 'Borrar').shadowRoot.querySelector('button').click());
    await eventually(() => leaves(space).map(({ id }) => id), (ids) => !ids.includes(voice.id), { message: 'the record removed' });
    assert.deepEqual(bytes(space, PART_2), prose);
    assert.ok(decisions(space).some(({ kind, commentId }) => kind === 'deleteComment' && commentId === voice.id));
  }));

// Since 24 December 2026 the menu lists the readings, not the finer labels (documento.md, P8).
test('commentlabels-1 · the Etiquetas menu counts each label and narrows the list to the checked ones', () =>
  withComments(async ({ browser }) => {
    const items = () => browser.execute(() => [...document.querySelectorAll('ki-menu[anchor="comment-labels"] ki-menu-item')]
      .map((item) => [item.textContent.trim(), item.getAttribute('shortcut') ?? item.shortcut, item.checked]));
    await browser.execute(() => document.getElementById('comment-labels').shadowRoot.querySelector('button').click());
    assert.deepEqual(await items(), [['Historia', '0', true], ['Corrección', '1', true], ['Escritura', '1', true], ['Tuyos', '0', true]]);
    await browser.execute(() => [...document.querySelectorAll('ki-menu[anchor="comment-labels"] ki-menu-item')].find((item) => item.textContent.trim() === 'Escritura').shadowRoot.querySelector('[part~="item"]').click());
    await eventually(() => browser.execute(() => document.querySelectorAll('vv-comment-card').length), (count) => count === 1, { message: 'one card left' });
    assert.equal((await items()).find(([name]) => name === 'Escritura')[2], false);
  }));
