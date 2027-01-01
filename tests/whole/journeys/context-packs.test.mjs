// gdd:packs-1, packs-2, packs-3, packs-5, packs-8 — Every editorial run starts from the pack of its task. (packs-4, packs-6
// and packs-7 are asked of the engine on a real author space: crates/engine/src/team/api/tests/pack.rs.)
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { requestDraft } from '../support/ai-drafts.mjs';
import { launchApp } from '../support/app.mjs';
import { makeChatSpace, sendChat } from '../support/chat.mjs';
import { fakeClaude, startReview, waitForRead, waitForText } from '../support/claude-review.mjs';
import { closeWords, withClose } from '../support/cycle-close.mjs';
import { openDialogFromTitleBar, pressConfirm } from '../support/publish.mjs';
import { makeReviewSpace, openComments } from '../support/review-comments.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

/** An app on a space with the fake Claude, and both cleaned up afterwards. */
async function withApp({ space = makeReviewSpace(), review = 'success' }, run) {
  const claude = fakeClaude({ review });
  let app;
  try {
    app = await launchApp(space, { env: claude.env });
    await run({ browser: app.browser, claude });
  } catch (error) {
    if (claude.saw('error')) throw new Error(claude.read('error'), { cause: error });
    throw error;
  } finally {
    await app?.close();
    claude.close();
    removeSpace(space);
  }
}

test('packs-1, packs-2, packs-3, packs-5, packs-8 · a review begins from the pack of its task, without what it may not read', () =>
  withApp({}, async ({ browser, claude }) => {
    await openComments(browser);
    await startReview(browser);
    // Since 24 December 2026 the panel says the part is read, not that a review ended.
    await waitForRead(browser);
    const { pack } = JSON.parse(claude.read('story-review'));
    assert.equal(pack.task, 'review');
    assert.equal(pack.part.id, 'branches/ep3-harvest-festival/ch-05-iris/part-2.md');
    assert.equal(pack.part.published, false);
    assert.ok(pack.decisions && pack.preferences && pack.whoKnowsWhat && pack.caps && pack.threads);
    assert.equal(pack.outline, undefined, 'a review does not plan');
    assert.equal(pack.previousPart.part.withheld, undefined, 'what is published is established fact, and a review is given it');
    assert.equal(pack.previousPart.part.draft, false);
    assert.ok(pack.previousPart.part.end.length > 0);
    for (const piece of Object.keys(pack).filter((key) => !['task', 'branch', 'scene', 'omitted', 'fullReads', 'note'].includes(key))) {
      assert.ok(pack.fullReads[piece], `${piece} names the read that gives it whole`);
    }
  }));

test('packs-8 · a conversation begins from its pack, and the part before is in it', () =>
  withApp({ space: makeChatSpace(), review: 'chat-documents' }, async ({ browser, claude }) => {
    await openComments(browser);
    await page(browser, 'click', 'Chat', 'panel');
    await waitForText(browser, 'Nueva conversación', 'panel');
    await sendChat(browser, '¿Cómo podría Theo descubrir el plan?');
    await waitForText(browser, 'Leyendo:', 'panel');
    claude.finish();
    await waitForText(browser, 'La campana marca la salida.', 'panel');
    const { pack } = JSON.parse(claude.read('story-chat'));
    assert.equal(pack.task, 'chat');
    assert.equal(pack.previousPart.part.withheld, undefined, 'a conversation may read the other parts');
    assert.equal(pack.previousPart.part.draft, false);
    assert.ok(pack.previousPart.part.end.length > 0);
    assert.ok(pack.episodePlan.exists && pack.whoKnowsWhat.roots);
  }));

test('packs-8 · a draft begins from the pack to write', () =>
  withApp({ space: makeChatSpace(), review: 'draft-first' }, async ({ browser, claude }) => {
    await openComments(browser);
    await requestDraft(browser);
    const { pack } = JSON.parse(claude.read('story-draft'));
    assert.equal(pack.task, 'write');
    assert.ok(pack.episodePlan.exists && pack.outline.exists && pack.previousPart.part.end.length > 0);
  }));

test('packs-8 · a cycle close begins from the pack to close, with «Dónde estamos»', () =>
  withClose({ review: 'close-hold' }, async ({ browser, claude }) => {
    await openDialogFromTitleBar(browser);
    await pressConfirm(browser);
    await closeWords(browser);
    claude.resume();
    await eventually(() => claude.saw('first-proposal'), Boolean, { message: 'the first MCP receipt' });
    const { pack } = JSON.parse(claude.read('story-close'));
    assert.equal(pack.task, 'close');
    assert.equal(pack.part.published, true);
    assert.equal(pack.whereWeAre.exists, true);
    assert.equal(pack.outline, undefined);
    claude.finish();
  }));
