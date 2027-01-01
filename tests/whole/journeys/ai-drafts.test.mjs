// gdd:drafts-1, drafts-2, drafts-3, drafts-4, drafts-5, drafts-6
import assert from 'node:assert/strict';
import { chmodSync, cpSync, existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { DRAFT, SECOND, openDraftRequest, requestDraft, withDrafts } from '../support/ai-drafts.mjs';
import { assertFixedLayer, seedTeam } from '../support/agent-run-layer.mjs';
import { waitForText } from '../support/claude-review.mjs';
import { holdSaveOf, saveOverWhileHeld } from '../support/hold-rename.mjs';
import { CHAPTER_6 } from '../support/mentions.mjs';
import { CHAPTER_5, FIXTURES, PART_2 } from '../support/paths.mjs';
import { DECISIONS, openComments } from '../support/review-comments.mjs';
import { replaceLastParagraph, text } from '../support/space.mjs';
import { chooseRow, chooseVersionsTab } from '../support/versions.mjs';
import { closeWork, eventually, expandAll, openBranch, page, statusBar, typeAtEnd } from '../support/ui.mjs';

const section = 'section[aria-label="Borrador de la IA"]';
const decisions = (space) => text(space, DECISIONS).trim().split('\n').map(JSON.parse);

test('drafts-1, drafts-2 · a draft starts in an empty branch and survives prose autosave as a proposal', () =>
  withDrafts(async (browser, space, fake) => {
    const before = text(space, PART_2);
    await openDraftRequest(browser);
    const field = await browser.$('ki-dialog ki-textarea').shadow$('textarea');
    assert.match(await field.getValue(), /La salida se prepara en el muelle/);
    assert.match(await field.getValue(), /El plan lleva a Iris a la verja/);
    await field.setValue('Deja el farol junto a la verja');
    await page(browser, 'click', 'Pedir borrador', 'dialog');
    await waitForText(browser, DRAFT, 'editor');
    assert.match(fake.read('prompt'), /Deja el farol junto a la verja/);
    // The draft agent read the story and the voice before writing (story-model-1, story-model-2).
    const story = JSON.parse(fake.read('story-draft'));
    assert.ok(story.voice.kind && story.state.currentPart && story.documents.plan.exists);
    for (const note of ['Qué mueve', 'Inventado', 'Decidido sin preguntar', 'Sube la marea.']) {
      await waitForText(browser, note, 'editor');
    }
    assert.equal(text(space, PART_2), before);
    await browser.execute(() => {
      const prose = document.querySelector('.prose-host > .ProseMirror');
      const range = document.createRange();
      range.selectNodeContents(prose.querySelector(':scope > p'));
      range.collapse(false);
      prose.focus();
      window.getSelection().removeAllRanges();
      window.getSelection().addRange(range);
      document.execCommand('insertText', false, 'La casa sigue vacía.');
    });
    await eventually(() => text(space, PART_2), (saved) => saved.includes('La casa sigue vacía.'));
    assert.ok(!text(space, PART_2).includes(DRAFT));
  }, { prepare: (space) => {
    const branch = path.join(space, PART_2);
    const original = text(space, PART_2);
    writeFileSync(branch, original.slice(0, original.indexOf('\n---\n', 4) + 5));
    const plan = path.join(space, path.dirname(CHAPTER_5), 'branch.md');
    writeFileSync(plan, `${text(space, path.relative(space, plan))}\n\nEl plan lleva a Iris a la verja.\n`);
  } }));

// agent-run-layer-4 (decided 20 December 2026): a draft gets the fixed layer the chat gets, and the same reads.
test('agent-run-layer-4 · a draft is given her identity, her profile, her work and her memories, and its task stays in the message', () =>
  withDrafts(async (browser, space, fake) => {
    await requestDraft(browser);
    assertFixedLayer(fake.read('draft-system'));
    assert.match(fake.read('prompt'), /^Draft a short passage in Spanish/);
    assert.doesNotMatch(fake.read('prompt'), /Somos el equipo de Marisa/, 'the layer is not in the message');
  }, { prepare: seedTeam }));

test('drafts-3 · accepting an edited draft inserts at the cursor and records paragraph authorship', () =>
  withDrafts(async (browser, space) => {
    const original = text(space, PART_2);
    await page(browser, 'caret', 0, 'beforeLast');
    await requestDraft(browser);
    await browser.execute((selector) => {
      const first = document.querySelector(`${selector} .ProseMirror p`);
      const range = document.createRange();
      range.selectNodeContents(first);
      range.collapse(false);
      first.closest('[contenteditable]').focus();
      window.getSelection().removeAllRanges();
      window.getSelection().addRange(range);
      document.execCommand('insertText', false, ' Despacio.');
    }, section);
    await waitForText(browser, `${DRAFT} Despacio.`, 'editor');
    assert.equal(text(space, PART_2), original);
    await page(browser, 'click', 'Aceptar', 'editor');
    await eventually(() => text(space, PART_2), (saved) => saved.includes(`${DRAFT} Despacio.`));
    const accepted = text(space, PART_2);
    assert.equal(accepted.replace(/\n\nIris dejó el farol\. Despacio\.\n\n—Gracias por subir\.\n\n/, ''), original);
    await eventually(() => browser.execute((selector) => Boolean(document.querySelector(selector)), section), (shown) => !shown);
    const entry = decisions(space).find(({ kind }) => kind === 'acceptDraft');
    assert.deepEqual(entry.paragraphs.map(({ rewritten }) => rewritten), [true, false]);
  }));

test('drafts-3 · accepting a draft leaves what she typed before it to be undone, as before', () =>
  withDrafts(async (browser, space) => {
    await typeAtEnd(browser, 0, ' Antes.', { gap: 10 });
    await eventually(() => text(space, PART_2), (saved) => saved.includes('Antes.'), { message: 'her words in the file' });
    await requestDraft(browser);
    await page(browser, 'click', 'Aceptar', 'editor');
    await eventually(() => text(space, PART_2), (saved) => saved.includes(DRAFT), { message: 'the draft in the file' });
    await eventually(() => browser.execute((selector) => Boolean(document.querySelector(selector)), section), (shown) => !shown);
    const first = async () => (await page(browser, 'editor')).blocks[0]?.text ?? '';
    await eventually(() => page(browser, 'editor'), (editor) => editor.blocks?.[0]?.editable, { message: 'the part open to type in' });
    await browser.execute(() => document.querySelector('.prose-host > .ProseMirror').focus());
    await browser.keys(['Meta', 'z']);
    await eventually(first, (words) => !words.includes('Antes.'), { timeout: 6000, message: 'what she typed before the draft undone' });
  }));

test('drafts-3 · a draft for a poem keeps its lines in the card and in the part', () =>
  withDrafts(async (browser, space, fake) => {
    await requestDraft(browser);
    assert.match(fake.read('prompt'), /This part is verse/);
    const stanza = () => browser.execute((selector) => document.querySelector(`${selector} .ProseMirror p`)?.innerText, section);
    assert.equal(await eventually(stanza, Boolean, { message: 'the first stanza of the draft' }), `${DRAFT}\n  Junto a la verja.`);
    await browser.execute((selector) => {
      const first = document.querySelector(`${selector} .ProseMirror p`);
      const range = document.createRange();
      range.selectNodeContents(first);
      range.collapse(false);
      first.closest('[contenteditable]').focus();
      window.getSelection().removeAllRanges();
      window.getSelection().addRange(range);
      document.execCommand('insertText', false, ' Despacio.');
    }, section);
    await waitForText(browser, 'Junto a la verja. Despacio.', 'editor');
    await page(browser, 'click', 'Aceptar', 'editor');
    await eventually(() => text(space, PART_2), (saved) => saved.includes(`${DRAFT}\n  Junto a la verja. Despacio.\n\n—Gracias por subir.`));
  }, { review: 'draft-verse', prepare: (space) => {
    const work = path.join(space, PART_2.split('/')[0], '.vivarium');
    const part = { id: 'part', label: 'Parte', noun: 'parte', plural: 'partes', gender: 'feminine', numbering: { mode: 'siblings', numerals: 'roman-parenthesized' }, publishable: true, hasScenes: true, verse: true };
    mkdirSync(work, { recursive: true });
    writeFileSync(path.join(work, 'types.json'), JSON.stringify({ types: [part] }));
  } }));

test('drafts-3 · an accept asked while the part cannot be saved says that nothing changed, and the draft waits to be accepted', () =>
  withDrafts(async (browser, space) => {
    const folder = path.join(space, path.dirname(PART_2));
    await page(browser, 'caret', 0, 'beforeLast');
    await requestDraft(browser);
    const before = text(space, PART_2);
    chmodSync(folder, 0o555);
    try {
      await typeAtEnd(browser, -1, ' Se oyó el ferry.', { gap: 10 });
      await eventually(() => statusBar(browser), (words) => /sin guardar|no se ha/i.test(words ?? ''), { message: 'the status bar saying it is not saved' });
      await page(browser, 'click', 'Aceptar', 'editor');
      await waitForText(browser, 'No se ha podido aceptar el borrador y no se ha tocado nada. Vuelve a intentarlo.');
      assert.equal(text(space, PART_2), before);
    } finally {
      chmodSync(folder, 0o755);
    }
    await page(browser, 'click', 'Aceptar', 'editor');
    await eventually(() => text(space, PART_2), (saved) => saved.includes(DRAFT) && saved.includes('Se oyó el ferry.'), { message: 'the draft and her words in the file' });
  }));

test('drafts-4, drafts-5 · each version can be restored after discarding', () =>
  withDrafts(async (browser, space, fake) => {
    const original = text(space, PART_2);
    await requestDraft(browser);
    assert.deepEqual(decisions(space).map(({ kind }) => kind), ['draft']);
    fake.set('connected', 'draft-second');
    await page(browser, 'click', 'Pedir otra versión', 'editor');
    await waitForText(browser, SECOND, 'editor');
    await page(browser, 'click', 'Versión anterior', 'editor');
    await waitForText(browser, DRAFT, 'editor');
    await page(browser, 'click', 'Versión siguiente', 'editor');
    await waitForText(browser, SECOND, 'editor');
    await page(browser, 'click', 'Descartar', 'editor');
    await waitForText(browser, 'Borrador descartado. Se guardó en Versiones.');
    assert.equal(text(space, PART_2), original);
    await eventually(() => decisions(space).map(({ kind }) => kind), (kinds) => kinds.includes('discardDraft'));
    assert.deepEqual(decisions(space).map(({ kind }) => kind), ['draft', 'draft', 'discardDraft']);
    await closeWork(browser);
    await openComments(browser);
    await chooseVersionsTab(browser);
    await waitForText(browser, 'Borrador de la IA · versión 1', 'panel');
    await chooseRow(browser, 'Borrador de la IA · versión 1');
    await waitForText(browser, DRAFT, 'editor');
    assert.equal(text(space, PART_2), original);
  }));

test('drafts-6 · CLI output and invalid MCP proposals cannot become author prose or a draft', () =>
  withDrafts(async (browser, space) => {
    const original = text(space, PART_2);
    await openDraftRequest(browser);
    await page(browser, 'click', 'Pedir borrador', 'dialog');
    await waitForText(browser, 'No se pudo preparar el borrador.');
    assert.equal(await browser.execute((selector) => Boolean(document.querySelector(selector)), section), false);
    assert.equal(text(space, PART_2), original);
  }, { review: 'draft-invalid' }));

test('drafts-3 · an accept refused by an outside edit writes nothing and leaves the branch\'s drafts working', async () => {
  const hold = holdSaveOf('part-2.md');
  await withDrafts(async (browser, space) => {
    const staging = mkdtempSync(path.join(tmpdir(), 'vivarium-other-program-'));
    try {
      const original = text(space, PART_2);
      await page(browser, 'caret', 0, 'beforeLast');
      await requestDraft(browser);
      const theirs = replaceLastParagraph(Buffer.from(original), 'La marea subía.').toString();
      const staged = path.join(staging, 'part-2.md');
      writeFileSync(staged, theirs);
      // The other program saves while Vivarium's accept is replacing the file.
      await page(browser, 'click', 'Aceptar', 'editor');
      await saveOverWhileHeld(hold, staged, path.join(space, PART_2));
      await eventually(() => text(space, PART_2), (saved) => saved.includes('La marea subía.'));
      assert.equal(text(space, PART_2), theirs);
      assert.ok(!decisions(space).some(({ kind }) => kind === 'acceptDraft'));
      // The editor adopts the outside edit; the draft can still be discarded and requested again.
      // The Prepare card of reorder-focus-and-prepare sits above the prose, so the adopted last paragraph is below the fold: scroll to it
      // before looking for it (the scenario, drafts-3, is unchanged).
      await eventually(async () => {
        await browser.execute(() => [...document.querySelectorAll('vv-editor-pane .ProseMirror > p')].find((p) => p.textContent.includes('La marea subía.'))?.scrollIntoView({ block: 'end' }));
        return page(browser, 'shownWords', 'editor');
      }, (shown) => shown?.some((word) => word.includes('La marea subía.')), { message: 'La marea subía.' });
      await page(browser, 'click', 'Descartar', 'editor');
      await waitForText(browser, 'Borrador descartado. Se guardó en Versiones.');
      assert.equal(text(space, PART_2), theirs);
      await page(browser, 'caret', 0, 'beforeLast');
      await requestDraft(browser);
      assert.equal(text(space, PART_2), theirs);
    } finally {
      rmSync(staging, { recursive: true, force: true });
    }
  }, { env: hold.env }).finally(() => hold.dispose());
});

test('drafts-6 · a draft run that writes a file in the work is stopped by the integrity audit and proposes nothing', () =>
  withDrafts(async (browser, space, fake) => {
    const original = text(space, PART_2);
    await openDraftRequest(browser);
    await page(browser, 'click', 'Pedir borrador', 'dialog');
    await eventually(() => fake.saw('prompt'), Boolean);
    writeFileSync(path.join(space, 'tidewater/where-we-are.md'), 'Written by the run');
    fake.finish();
    await waitForText(browser, 'No se pudo preparar el borrador.');
    assert.equal(await browser.execute((selector) => Boolean(document.querySelector(selector)), section), false);
    assert.equal(text(space, PART_2), original);
    assert.ok(!existsSync(path.join(space, DECISIONS)) || !decisions(space).some(({ kind }) => kind === 'draft'));
  }, { review: 'draft-hold' }));

test('drafts-1 · a draft of a part she moves while another is open ends in the window too', () =>
  withDrafts(async (browser, space, fake) => {
    const bar = () => statusBar(browser);
    await openDraftRequest(browser);
    await page(browser, 'click', 'Pedir borrador', 'dialog');
    await eventually(() => fake.saw('prompt'), Boolean);
    await expandAll(browser);
    await openBranch(browser, 'Parte (III)');
    // Option and the down arrow on the row of the part being drafted takes it to the next chapter.
    await browser.execute((id) => {
      const opener = document.querySelector(`[data-branch="${id}"] .vv-row-open`);
      opener.focus();
      opener.dispatchEvent(new KeyboardEvent('keydown', { bubbles: true, cancelable: true, altKey: true, key: 'ArrowDown' }));
    }, PART_2.slice('tidewater/'.length));
    await eventually(() => existsSync(path.join(space, PART_2)), (there) => !there, { message: 'the part moved' });
    assert.match(await bar(), /está escribiendo un borrador/);
    fake.finish();
    await eventually(bar, (words) => !words.includes('está escribiendo un borrador'), { message: 'no draft being written' });
    await openDraftRequest(browser);
  }, { review: 'draft-hold', prepare: (space) => {
    cpSync(path.join(FIXTURES, 'mentions/ch-06-barca'), path.join(space, CHAPTER_6), { recursive: true });
  } }));
