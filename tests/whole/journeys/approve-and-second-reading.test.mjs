// gdd:second-1 … second-23 — E83, E84 — A part is approved at once, or read first by another model that leaves comments only.
// AprobarEstados draws each state. Nothing the reading says, or fails to say, keeps the part from being approved.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { DRAFT, requestDraft } from '../support/ai-drafts.mjs';
import { makeChatSpace, sendChat } from '../support/chat.mjs';
import { openDeliveries, pressDelivery } from '../support/deliveries.mjs';
import { DICTIONARY } from '../support/language.mjs';
import { PART_2 } from '../support/paths.mjs';
import { DAY, decisions, lockLine, pressState } from '../support/publication.mjs';
import { clickComments, makeReviewSpace, openComments } from '../support/review-comments.mjs';
import { FINDING, approve, approved, cardOf, comments, noCard, press, pressToast, readings, seen, statusOf, toastOf, until, withReading } from '../support/second-reading.mjs';
import { openSection, savedSettings } from '../support/settings.mjs';
import { bytes } from '../support/space.mjs';
import { eventually, openBranch, openView, page, typeAtEnd, waitForLibrary } from '../support/ui.mjs';

const CODEX_READS = 'Codex está leyendo la parte (II)';
const FOUND = 'Codex la ha leído y deja 1 comentario';
const CHANGED = 'Has cambiado la parte después de aprobarla';
const held = { orders: { hold: true } };

test('second-1 · the model that did not write it reads the part, and with nothing to say it is approved and can be taken back', () =>
  withReading({}, async ({ browser, space, codex }) => {
    const original = bytes(space, PART_2).toString();
    await approve(browser);
    const { toast } = await toastOf(browser, 'Parte (II) aprobada, sin comentarios');
    assert.equal(toast.action, 'Deshacer');
    await approved(space);
    assert.match(codex.prompt(), /^This is an independent second reading/);
    assert.equal(bytes(space, PART_2).toString(), original.replace(/^status: .*$/m, 'status: approved'), 'the reading wrote nothing into the part');
    const [reading] = readings(space);
    assert.deepEqual([reading.outcome, reading.reader, reading.comments, reading.trigger], ['ran', 'codex', 0, 'approve']);
    const { card, badge, offered } = await until(browser, (shown) => shown.badge === 'Aprobada', 'the badge');
    assert.deepEqual([card, badge, offered], [null, 'Aprobada', false]);
    await pressToast(browser, 'Deshacer');
    await until(browser, (shown) => shown.badge === 'Borrador' && shown.offered, 'the draft again');
    assert.equal(bytes(space, PART_2).toString(), original);
  }));

test('second-2 · with comments it stays a draft until the author says, and approving keeps them', () =>
  withReading({ codex: [FINDING] }, async ({ browser, space }) => {
    await approve(browser);
    const card = await cardOf(browser, FOUND);
    assert.equal(card.body, 'Está en el panel. La parte sigue en borrador hasta que tú digas.');
    assert.deepEqual(card.actions, ['Aprobar', 'Seguir en borrador']);
    assert.equal(statusOf(space), 'draft');
    const { groups, offered } = await until(browser, (shown) => shown.groups?.length === 1, 'the group of the panel');
    assert.deepEqual(groups, ['Segunda lectura · Codex · ahora']);
    assert.equal(offered, false, 'the card has the button now');
    await press(browser, 'Aprobar');
    await toastOf(browser, 'Parte (II) aprobada');
    await approved(space);
    assert.deepEqual(comments(space).map(({ status }) => status), ['open']);
    assert.equal(readings(space).length, 1, 'approving after it is not another reading');
    assert.equal((await until(browser, (shown) => shown.card === null, 'no card')).groups.length, 1, 'and the group stays');
  }));

test('second-3 · «Seguir en borrador» puts the card away, and asking again approves the text that was already read', () =>
  withReading({ codex: [FINDING] }, async ({ browser, space }) => {
    await approve(browser);
    await cardOf(browser, FOUND);
    await press(browser, 'Seguir en borrador');
    const { offered } = await noCard(browser);
    assert.equal(offered, true);
    assert.equal(statusOf(space), 'draft');
    assert.equal(comments(space).length, 1);
    await approve(browser);
    await approved(space);
    assert.equal(readings(space).length, 1);
  }));

test('second-4 · while it reads the card says who and where, from any view, and the author goes on writing', () =>
  withReading(held, async ({ browser, space, codex }) => {
    await approve(browser);
    const card = await cardOf(browser, CODEX_READS);
    assert.equal(card.body, 'No sabe quién escribió qué. Solo deja comentarios; tu texto no cambia.');
    assert.deepEqual(card.phases, ['Historia:now', 'Escritura:next', 'Corrección:next']);
    assert.deepEqual([card.actions, card.aside], [['Parar', 'Aprobar sin esperar'], 'Puedes seguir escribiendo']);
    assert.equal(card.focused, true, 'the button she pressed is gone: the focus goes to the card');
    const { coming, bar, offered } = await until(browser, (shown) => shown.coming, 'the place of the comments');
    assert.deepEqual([coming, offered], [true, false]);
    assert.ok(bar.includes(CODEX_READS));
    codex.letRuns(1);
    await until(browser, (shown) => shown.card?.phases[1] === 'Escritura:now', 'the second reading of the three');
    await openView(browser, 'Mapa');
    assert.equal((await until(browser, (shown) => shown.bar.includes(CODEX_READS), 'the bar in another view')).stops, true);
    await openBranch(browser, 'Parte (II)');
    await typeAtEnd(browser, 0, ' Y calló.');
    const writing = await until(browser, (shown) => shown.card?.body.startsWith('Lee la versión de la'), 'the text it holds');
    assert.match(writing.card.body, /^Lee la versión de las? \d{1,2}:\d{2}\. Has cambiado un párrafo después\.$/);
    codex.finish();
    const end = await cardOf(browser, 'Codex la ha leído, sin comentarios');
    assert.equal(end.body, 'La parte sigue en borrador hasta que tú digas. Has cambiado 1 párrafo desde que empezó.');
    assert.equal(statusOf(space), 'draft', 'what she wrote after was not read: she says');
    await press(browser, 'Aprobar');
    await approved(space);
  }));

test('second-5 · «Parar» stops it, and «Seguir» goes on from there', () =>
  withReading({ codex: [FINDING], ...held }, async ({ browser, space, codex }) => {
    await approve(browser);
    await cardOf(browser, CODEX_READS);
    codex.letRuns(2);
    await until(browser, (shown) => shown.card?.phases[2] === 'Corrección:now', 'the last of the three');
    await press(browser, 'Parar');
    const stopped = await toastOf(browser, 'Lectura parada');
    assert.equal(stopped.toast.action, 'Seguir');
    assert.deepEqual([stopped.card, stopped.offered], [null, true]);
    assert.equal(comments(space).length, 1, 'what it had left is kept');
    await pressToast(browser, 'Seguir');
    assert.deepEqual((await cardOf(browser, CODEX_READS)).phases, ['Historia:done', 'Escritura:done', 'Corrección:now']);
    codex.finish();
    await cardOf(browser, FOUND);
  }));

test('second-6 · «Aprobar sin esperar» stops the reading, approves and leaves it said in the history', () =>
  withReading(held, async ({ browser, space }) => {
    await approve(browser);
    await cardOf(browser, CODEX_READS);
    await press(browser, 'Aprobar sin esperar');
    await toastOf(browser, 'Parte (II) aprobada');
    await approved(space);
    assert.equal((await seen(browser)).card, null);
    assert.deepEqual(readings(space).map(({ outcome, reason }) => [outcome, reason]), [['skipped', 'declined']]);
  }));

test('second-7 · when it cannot read, the card says why and offers it again, the other model, or approving without it', () =>
  withReading({ orders: { run: 'expired' }, claude: { review: 'second' } }, async ({ browser, space }) => {
    await approve(browser);
    const card = await cardOf(browser, 'Codex no ha podido leerla');
    assert.ok(card.body.endsWith('No hay comentarios a medias y la parte sigue en borrador.'), card.body);
    assert.deepEqual(card.actions, ['Volver a intentarlo', 'Que la lea Claude', 'Aprobar sin lectura']);
    assert.equal(statusOf(space), 'draft');
    await press(browser, 'Volver a intentarlo');
    await eventually(() => readings(space).length, (times) => times === 2, { message: 'it was tried again' });
    await cardOf(browser, 'Codex no ha podido leerla');
    await press(browser, 'Que la lea Claude');
    await cardOf(browser, 'Claude la ha leído y deja 1 comentario');
    assert.equal(comments(space)[0].model, 'claude');
  }));

test('second-22 · asked while the AI answers in the chat, the card says that it is busy, and it can be asked again', () =>
  withReading({ space: makeChatSpace(), claude: { review: 'chat-thinking' }, open: openComments }, async ({ browser, space, claude }) => {
    await page(browser, 'click', 'Chat', 'panel');
    await sendChat(browser, '¿Qué falla en la parte?');
    await eventually(() => claude.saw('chat-message'), Boolean, { message: 'the reply is under way' });
    await approve(browser);
    const card = await cardOf(browser, 'Codex no ha podido leerla');
    assert.equal(card.body, 'La IA está con otra cosa en este momento. No hay comentarios a medias y la parte sigue en borrador.');
    assert.deepEqual([statusOf(space), readings(space)], ['draft', []]);
    claude.finish();
    // Asking for the reading took the panel to the comments.
    await page(browser, 'click', 'Chat', 'panel');
    const writing = () => browser.execute(() => document.querySelector('vv-chat-composer ki-prompt-input')?.status);
    await eventually(writing, (status) => status === 'idle', { message: 'the end of the reply' });
    await press(browser, 'Volver a intentarlo');
    await approved(space);
  }));

test('second-23 · what reads the part ends with Vivarium, even when Vivarium is killed', () =>
  withReading(held, async ({ app, browser, claude }) => {
    const reader = `${path.dirname(claude.env.SHELL)}/codex exec`;
    const readers = () => execFileSync('ps', ['-A', '-o', 'command='], { encoding: 'utf8' }).split('\n').filter((line) => line.includes(reader));
    await approve(browser);
    await eventually(readers, ({ length }) => length > 0, { message: 'Codex reading the part' });
    await app.crash();
    await eventually(readers, ({ length }) => length === 0, { message: 'nothing left of it' });
  }));

test('second-8 · at its limit the other model comes first, and «Aprobar sin lectura» approves', () =>
  withReading({ orders: { run: 'limit' } }, async ({ browser, space }) => {
    await approve(browser);
    const card = await cardOf(browser, 'Codex ha llegado a su límite');
    assert.deepEqual(card.actions, ['Que la lea Claude', 'Aprobar sin lectura']);
    await press(browser, 'Aprobar sin lectura');
    await toastOf(browser, 'Parte (II) aprobada');
    await approved(space);
  }));

test('second-9 · a limit that says when it ends says it here, and with one model it can only be asked again', () =>
  withReading({ codex: null, claude: { review: 'limit-reset' }, settings: { secondReading: true } }, async ({ browser }) => {
    await approve(browser);
    const card = await cardOf(browser, 'Claude ha llegado a su límite');
    assert.match(card.body, /^Se renueva (hoy|el \d+ de \w+( de \d{4})?) a las? \d{1,2}:\d{2}\./);
    assert.deepEqual(card.actions, ['Volver a intentarlo', 'Aprobar sin lectura']);
  }));

test('second-10 · with one model connected it reads in a new conversation, and says so', () =>
  withReading({ codex: null, claude: { review: 'hold' }, settings: { secondReading: true } }, async ({ browser, claude, space }) => {
    await approve(browser);
    const card = await cardOf(browser, 'Claude está leyendo la parte (II)');
    assert.equal(card.body, 'Solo tienes Claude. La lee en una conversación nueva, sin saber cómo se escribió.');
    claude.resume();
    claude.finish();
    await cardOf(browser, 'Claude la ha leído y deja 1 comentario');
    assert.equal(readings(space)[0].reader, 'claude');
  }));

test('second-11 · without AI the part is approved when she presses, and nothing says that something is missing', () =>
  withReading({ codex: null, claude: { state: 'missing' }, settings: { secondReading: true } }, async ({ browser, space }) => {
    await approve(browser);
    await toastOf(browser, 'Parte (II) aprobada');
    await approved(space);
    assert.equal((await seen(browser)).card, null);
    assert.deepEqual(readings(space).map(({ reason }) => reason), ['noModel']);
  }));

test('second-12 · with the setting off nobody reads: it is approved at once', () =>
  withReading({ settings: { secondReading: false } }, async ({ browser, space, codex }) => {
    await approve(browser);
    await toastOf(browser, 'Parte (II) aprobada');
    await approved(space);
    assert.equal(codex.prompt(), null);
    assert.deepEqual(readings(space).map(({ reason }) => reason), ['off']);
  }));

const openLibraryOnly = (browser) => waitForLibrary(browser);
const settingSwitch = (browser, act) => browser.execute((press) => {
  const field = [...document.querySelectorAll('vv-models-settings ki-switch')].find((item) => item.textContent.includes('Segunda lectura antes de aprobar'));
  if (press) field.click();
  return field.checked;
}, act);

for (const [models, codex, on] of [['two models', [], true], ['one', null, false]]) {
  test(`second-13 · with ${models} connected the setting starts ${on ? 'on' : 'off'}, and what she says is kept in her space`, () =>
    withReading({ codex, open: openLibraryOnly }, async ({ browser, space }) => {
      await openSection(browser, 'Modelos y salud', 'Segunda lectura antes de aprobar');
      await eventually(() => settingSwitch(browser, false), (value) => value === on, { message: 'the switch' });
      await settingSwitch(browser, true);
      await eventually(() => savedSettings(space).secondReading, (value) => value === !on, { message: 'the setting is kept' });
    }));
}

test('second-14 · what she accepts of an AI draft is read by the other model, which approves nothing', () =>
  withReading({ space: makeChatSpace(), codex: [{ ...FINDING, quote: DRAFT }], settings: null, claude: { review: 'draft-first' }, open: openComments, ...held }, async ({ browser, space, codex }) => {
    await requestDraft(browser);
    await page(browser, 'click', 'Aceptar', 'editor');
    const card = await cardOf(browser, 'Codex está leyendo lo que has aceptado');
    assert.equal(card.body, 'Lo escribió Claude, así que lo lee otro.');
    assert.deepEqual(card.actions, ['Parar']);
    assert.equal((await seen(browser)).offered, true, 'the part can be approved meanwhile');
    codex.finish();
    await noCard(browser);
    await clickComments(browser);
    await until(browser, (shown) => shown.groups?.length === 1, 'its comment in the panel');
    assert.equal(statusOf(space), 'draft');
    const [reading] = readings(space);
    assert.deepEqual([reading.reader, reading.writer, reading.trigger], ['codex', 'claude', 'draftAccepted']);
  }));

const unlock = async (browser) => {
  await eventually(() => lockLine(browser), Boolean, { message: 'the lock line' });
  await page(browser, 'click', 'Editar igualmente', 'editor');
  await eventually(() => lockLine(browser), (line) => line === null, { message: 'the text can be edited' });
};

/** Rubs out the last letters of the first paragraph: the key of the system does not reach the window, its editing command does. */
const rubOut = async (browser, letters) => {
  await page(browser, 'caret', 0, 'end');
  for (let at = 0; at < letters; at += 1) await browser.execute(() => document.execCommand('delete'));
};

test('second-21 · the line she is writing stays where it is while the card comes, changes and goes', () => {
  const space = makeReviewSpace();
  const more = Array.from({ length: 40 }, (_, at) => `\nLa marea número ${at} subió despacio hasta el muelle viejo y dejó la madera oscura.\n`).join('');
  writeFileSync(path.join(space, PART_2), bytes(space, PART_2).toString() + more);
  return withReading({ space, codex: [FINDING], ...held }, async ({ browser, codex }) => {
    const LINE = 24;
    const top = () => browser.execute((at) => document.querySelectorAll('.ProseMirror > p')[at].getBoundingClientRect().top, LINE);
    const stays = async (from, message) => assert.ok(Math.abs((await top()) - from) < 1.5, `${message}: ${from} → ${await top()}`);
    await approve(browser);
    await cardOf(browser, CODEX_READS);
    await browser.execute((at) => document.querySelectorAll('.ProseMirror > p')[at].scrollIntoView({ block: 'center' }), LINE);
    await typeAtEnd(browser, LINE, ' Ya.');
    await until(browser, (shown) => shown.card?.body.startsWith('Lee la versión de la'), 'the text it holds');
    const reading = await top();
    codex.finish();
    await cardOf(browser, FOUND);
    await sleep(300);
    await stays(reading, 'the reading ended');
    await press(browser, 'Seguir en borrador');
    await noCard(browser);
    await sleep(300);
    await stays(reading, 'the card went');
  });
});

test('second-15 · an approved part she changes is a draft again, shows what changed and can stay approved', () =>
  withReading({ status: 'approved' }, async ({ browser, space, codex }) => {
    await unlock(browser);
    await typeAtEnd(browser, 0, ' Y calló.');
    const card = await cardOf(browser, CHANGED);
    assert.equal(card.body, 'Vuelve a borrador para que no salga sin mirarla.');
    assert.deepEqual(card.actions, ['Ver qué cambió', 'Dejarla aprobada', 'Seguir en borrador']);
    const { badge, offered } = await until(browser, (shown) => shown.badge === 'Borrador', 'the badge');
    assert.deepEqual([badge, offered], ['Borrador', true]);
    await press(browser, 'Ver qué cambió');
    const looked = await until(browser, (shown) => shown.card?.changes.length > 0, 'what changed');
    assert.ok(looked.card.changes.some((line) => line.endsWith('Y calló.')), looked.card.changes.join('\n'));
    await press(browser, 'Ocultar');
    await press(browser, 'Dejarla aprobada');
    await approved(space);
    assert.equal((await noCard(browser)).badge, 'Aprobada');
    assert.equal(codex.prompt(), null, 'she looked at it herself: nobody reads it');
  }));

test('second-16 · putting back the text she approved makes the part approved again by itself', () =>
  withReading({ status: 'approved' }, async ({ browser, space }) => {
    await unlock(browser);
    await typeAtEnd(browser, 0, ' ya');
    await cardOf(browser, CHANGED);
    await rubOut(browser, 3);
    await approved(space);
    assert.equal((await noCard(browser)).badge, 'Aprobada');
  }));

test('second-22 · an approved part is a draft again, too, when she keeps her text over what another program wrote', () =>
  withReading({ status: 'approved' }, async ({ browser, space }) => {
    await unlock(browser);
    await typeAtEnd(browser, 0, ' Y calló.');
    writeFileSync(path.join(space, PART_2), `${bytes(space, PART_2)}\nLa marea subió.\n`);
    await page(browser, 'click', 'Mantener la mía', 'dialog');
    await cardOf(browser, CHANGED);
    assert.equal((await until(browser, (shown) => shown.badge === 'Borrador', 'the badge')).offered, true);
    assert.deepEqual([statusOf(space), bytes(space, PART_2).includes('Y calló.'), bytes(space, PART_2).includes('La marea subió.')], ['draft', true, false]);
  }));

test('second-17 · «Seguir en borrador» on a changed part leaves it a draft like any other', () =>
  withReading({ status: 'approved' }, async ({ browser, space }) => {
    await unlock(browser);
    await typeAtEnd(browser, 0, ' Y calló.');
    await cardOf(browser, CHANGED);
    await press(browser, 'Seguir en borrador');
    assert.equal((await noCard(browser)).offered, true);
    await openBranch(browser, 'Parte (I)');
    await openBranch(browser, 'Parte (II)');
    assert.deepEqual([(await seen(browser)).card, statusOf(space)], [null, 'draft']);
  }));

test('second-18 · correcting a misspelling does not return an approved part to draft', () =>
  withReading({ status: 'approved', env: { VIVARIUM_DEBUG_SPELLING: `${DICTIONARY} calló` } }, async ({ browser, space }) => {
    await unlock(browser);
    await typeAtEnd(browser, 0, ' calo');
    await cardOf(browser, CHANGED);
    await press(browser, 'Dejarla aprobada');
    await approved(space);
    await unlock(browser);
    await rubOut(browser, 1);
    await typeAtEnd(browser, 0, 'ló');
    await eventually(() => bytes(space, PART_2).toString().includes(' calló'), Boolean, { message: 'the word saved' });
    assert.deepEqual([statusOf(space), (await seen(browser)).card], ['approved', null]);
  }));

test('second-19 · «Dar por aprobada» from Entregas takes her to the part another model reads first', () =>
  withReading({ ...held, status: 'draft', day: DAY }, async ({ browser, space, codex }) => {
    await openDeliveries(browser);
    await pressDelivery(browser, DAY, 'Dar por aprobada');
    await cardOf(browser, CODEX_READS);
    codex.finish();
    await toastOf(browser, 'Parte (II) aprobada, sin comentarios');
    await eventually(() => statusOf(space), (status) => status === 'scheduled', { message: 'approved, on the day it had' });
  }));

test('second-20 · from the menu «⋯» too, and the part is approved by itself while she is in another', () =>
  withReading(held, async ({ browser, space, codex }) => {
    await pressState(browser, 'Aprobar');
    await cardOf(browser, CODEX_READS);
    await openBranch(browser, 'Parte (I)');
    assert.equal((await noCard(browser)).bar.includes(CODEX_READS), true);
    codex.finish();
    await toastOf(browser, 'Parte (II) aprobada, sin comentarios');
    await approved(space);
    assert.ok(decisions(space).some((line) => line.kind === 'secondReading' && line.outcome === 'ran'));
  }));
