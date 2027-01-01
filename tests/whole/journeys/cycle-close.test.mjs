// gdd:close-1, close-2, close-15, close-16, close-24, close-25, close-27, close-3, close-4, close-5,
// close-6, close-17, close-19, close-7, close-18, close-8, close-20, close-9, close-21, close-26
import assert from 'node:assert/strict';
import { cpSync, existsSync, mkdtempSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { waitForText } from '../support/claude-review.mjs';
import { accept, action, authorFiles, CLOSE_FILE, closeWords, confirmed, FACT, finish, later, pending, PUBLISH_LINE, publish, ready, reopen, ROOT_FILE, SECTION, UNAVAILABLE, waitForExit, withClose } from '../support/cycle-close.mjs';
import { assertFixedLayer, seedTeam, waitingLayers } from '../support/agent-run-layer.mjs';
import { PART_2 } from '../support/paths.mjs';
import { reviewFromMenu, decisionLines, DECISIONS, markedBytes, openDialogFromTitleBar, pressConfirm, WORK } from '../support/publish.mjs';
import { CLOSE_PART_2, OLDER_TEXT, PART_1, TEXT, WHERE, whereWeAreFile } from '../support/resume.mjs';
import { bytes, git, snapshot, splitBranch, text } from '../support/space.mjs';
import { closeWork, eventually, expandAll, openBranch, openWork, page, typeAtEnd } from '../support/ui.mjs';
import { refuseNext } from '../support/refusals.mjs';
import { answersHeld, slow } from '../support/waits.mjs';

const latest = (space) => git(space, 'rev-parse', 'HEAD');
const statuses = (space) => pending(space).map(({ status }) => status);
const decisions = (space) => decisionLines(space).map(JSON.parse);
const rootTarget = 'Iris · Personaje';
const stateTarget = OLDER_TEXT.split('; ')[0];
const account = 'Lía Montero <lia@example.invalid>';

async function applyBoth(browser, space) {
  await accept(browser, rootTarget);
  await waitForText(browser, '1 de 2 aceptadas');
  await accept(browser, stateTarget);
  await waitForText(browser, '2 de 2 aceptadas');
  assert.deepEqual(statuses(space), ['accepted', 'accepted']);
}

test('close-1, close-2, close-7, close-9, close-24 · publish hands over immediately and pending proposals survive leaving', () => withClose({ review: 'close-hold' }, async ({ browser, space, claude }) => {
  const original = bytes(space, PART_2);
  const before = authorFiles(space);
  const head = latest(space);
  assert.ok((await openDialogFromTitleBar(browser)).includes(PUBLISH_LINE));
  await pressConfirm(browser);
  await closeWords(browser);
  await waitForText(browser, 'Parte (II) publicada hoy');
  await waitForText(browser, 'Lo que cambió en esta parte, para no perder el hilo. Nada se escribe hasta que lo aceptes.');
  assert.deepEqual(pending(space), []);
  assert.deepEqual(bytes(space, PART_2), markedBytes(original, '2026-12-09'));
  const published = authorFiles(space);
  delete before[PART_2];
  delete published[PART_2];
  assert.deepEqual(published, before);
  claude.resume();
  await eventually(() => claude.saw('first-proposal'), Boolean, { message: 'the first MCP receipt' });
  // The close read where the story stands and who knows what before it proposed anything (story-model-3, story-model-4).
  const story = JSON.parse(claude.read('story-close'));
  assert.ok(story.state.currentPart.lastPublished && story.knowledge.roots && story.voice.kind);
  assert.deepEqual(statuses(space), ['pending']);
  claude.finish();
  await ready(browser);
  for (const words of ['Raíces', 'Dónde estamos', FACT, 'Iris no se ha fijado en nada.', 'Iris ha visto el cordel asomar del abrigo.']) {
    await waitForText(browser, words);
  }
  const proposals = pending(space);
  const pid = claude.read('pid');
  const settled = authorFiles(space);
  delete settled[PART_2];
  assert.deepEqual(settled, before);
  assert.deepEqual(statuses(space), ['pending', 'pending']);
  await later(browser);
  await waitForExit(browser);
  assert.equal(latest(space), head);
  await reopen(browser);
  await ready(browser);
  assert.equal(claude.read('pid'), pid);
  assert.deepEqual(pending(space), proposals);
}));

test('close-15, close-18 · a published part opens a fresh close and refuses other targets', () => withClose({ prepublished: true, review: 'close-outside' }, async ({ browser, space, claude }) => {
  const before = authorFiles(space);
  await reopen(browser);
  await ready(browser);
  assert.ok(claude.saw('refused'));
  assert.deepEqual(statuses(space), ['pending', 'pending']);
  assert.ok(!existsSync(path.join(space, 'fuera.md')));
  assert.deepEqual(authorFiles(space), before);
}));

test('close-25, close-27 · publish works signed out and retry uses the recorded publication', () => withClose({ state: 'signedOut' }, async ({ browser, space, claude }) => {
  const original = bytes(space, PART_2);
  const before = authorFiles(space);
  await publish(browser);
  await waitForText(browser, UNAVAILABLE);
  assert.deepEqual(pending(space), []);
  assert.deepEqual(bytes(space, PART_2), markedBytes(original, '2026-12-09'));
  const published = authorFiles(space);
  delete before[PART_2];
  const { [PART_2]: _part, ...rest } = published;
  assert.deepEqual(rest, before);
  await later(browser);
  await waitForExit(browser);
  claude.set('connected', 'close');
  await reopen(browser);
  await ready(browser);
  await waitForText(browser, 'Parte (II) publicada hoy');
  assert.deepEqual(statuses(space), ['pending', 'pending']);
  assert.deepEqual(authorFiles(space), published);
}));

// agent-run-layer-3 (decided 20 December 2026): the close of a part gets the fixed layer the chat gets.
test('agent-run-layer-3 · the close of a part is given her identity, her profile, her work and her memories, and only proposes', () => withClose({ prepare: seedTeam }, async ({ app, browser, space, claude }) => {
  const layer = (names) => Object.fromEntries(Object.entries(snapshot(space)).filter(([name]) => name.includes('.vivarium/agent/') && !name.includes('/journal/') && names.test(name)));
  const kept = layer(/\.md$/);
  assert.ok((await openDialogFromTitleBar(browser)).includes(PUBLISH_LINE));
  await pressConfirm(browser);
  await closeWords(browser);
  await eventually(() => claude.saw('first-proposal'), Boolean, { message: 'the first MCP receipt' });
  assertFixedLayer(claude.read('close-system'));
  await eventually(() => waitingLayers(app.home), (left) => left.length === 0, { message: 'the layer file is gone when the run ends' });
  assert.deepEqual(layer(/\.md$/), kept, 'the close writes none of her files of the layer');
}));

test('close-3, close-16 · accepting the fact splices its section and survives a restart exactly once', () => withClose({}, async ({ browser, space, claude, restart }) => {
  const source = text(space, ROOT_FILE);
  const head = latest(space);
  await publish(browser);
  await ready(browser);
  await accept(browser, rootTarget);
  await waitForText(browser, '1 de 2 aceptadas');
  const pid = claude.read('pid');
  await later(browser);
  await waitForExit(browser);
  const next = await restart({ quit: true });
  await reopen(next);
  await waitForText(next, '1 de 2 aceptadas');
  assert.deepEqual(statuses(space), ['accepted', 'pending']);
  assert.deepEqual(await next.execute(() => [...document.querySelectorAll('vv-cycle-close .vv-prop')][0].querySelectorAll('ki-button').length), 0);
  assert.equal(text(space, ROOT_FILE), confirmed(source.replace(SECTION, `${SECTION}\n\n${FACT}`), text(space, ROOT_FILE)));
  assert.deepEqual(decisions(space).map(({ kind, target, proposedBy, provider, decidedBy, proposal }) => ({ kind, target, proposedBy, provider, decidedBy, proposal })), [
    { kind: 'acceptClose', target: 'roots/characters/iris.md', proposedBy: 'ai', provider: 'claude', decidedBy: 'author', proposal: `${SECTION}\n\n${FACT}` },
  ]);
  assert.equal(latest(space), head);
  assert.equal(claude.read('pid'), pid);
}));

/** What a card says under its own text, when it is on screen: a notice she would have to scroll to is no notice. */
const saidOnCard = (browser, target) => browser.execute((card) => {
  const proposal = [...document.querySelectorAll('vv-cycle-close .vv-prop')].find((item) => item.textContent.includes(card));
  const issue = proposal?.querySelector('.issue');
  const box = issue?.getBoundingClientRect();
  return box && box.height > 0 && box.bottom <= innerHeight ? issue.textContent.trim() : null;
}, target);

test('close-3 · two changes of the same root are both accepted, whichever goes first', () => withClose({ review: 'close-siblings' }, async ({ browser, space }) => {
  await publish(browser);
  await waitForText(browser, '0 de 3 aceptadas');
  await waitForText(browser, 'Claude · listo');
  await accept(browser, FACT);
  await waitForText(browser, '1 de 3 aceptadas');
  await accept(browser, 'en la barca');
  await waitForText(browser, '2 de 3 aceptadas');
  const root = text(space, ROOT_FILE);
  assert.ok(root.includes(FACT) && root.includes('Iris guardó el farol en la barca.'), root);
}));

test('close-19 · a quote moved to another root section stays pending', () => withClose({ review: 'close-sentence' }, async ({ browser, space }) => {
  await publish(browser);
  await ready(browser);
  const changed = text(space, ROOT_FILE)
    .replace(SECTION, '## Hechos')
    .replace('Sin cambios.', 'Iris guardó el farol.');
  writeFileSync(path.join(space, ROOT_FILE), changed);
  await accept(browser, rootTarget);
  await waitForText(browser, 'El texto cambió desde esta propuesta; no se ha aplicado.');
  assert.match(await saidOnCard(browser, rootTarget) ?? '', /^El texto cambió desde esta propuesta/);
  assert.equal(text(space, ROOT_FILE), changed);
  assert.deepEqual(statuses(space), ['pending', 'pending']);
  assert.deepEqual(decisions(space), []);
}));

for (const gap of ['\n\n', '']) {
  test(`close-3 · the preview shows ${gap ? 'a new paragraph' : 'a direct join'}`, () => withClose({ review: gap ? 'close' : 'close-inline' }, async ({ browser, space }) => {
    await publish(browser);
    await ready(browser);
    const preview = await browser.execute(() => {
      const card = document.querySelector('vv-cycle-close vv-close-proposal');
      const change = card.querySelector('.root-change');
      return { text: change.textContent, markdown: change.title };
    });
    const replacement = SECTION + gap + FACT;
    assert.ok(preview.markdown.includes(JSON.stringify(replacement)));
    assert.equal(preview.text, gap ? FACT : replacement);
    const source = text(space, ROOT_FILE);
    await accept(browser, rootTarget);
    await waitForText(browser, '1 de 2 aceptadas');
    assert.equal(text(space, ROOT_FILE), confirmed(source.replace(SECTION, replacement), text(space, ROOT_FILE)));
  }));
}

test('close-7, close-16 · reopening an interrupted run keeps Iris and runs again for the missing proposal', () => withClose({ review: 'close-hold' }, async ({ browser, space, claude, restart }) => {
  await publish(browser);
  claude.resume();
  await eventually(() => claude.saw('first-proposal'), Boolean, { message: 'the first proposal reaching disk' });
  const [first] = pending(space);
  const pid = claude.read('pid');
  claude.set('connected', 'close');
  const next = await restart({ quit: true });
  await reopen(next);
  await ready(next);
  assert.notEqual(claude.read('pid'), pid);
  assert.deepEqual(statuses(space), ['pending', 'pending']);
  assert.deepEqual(pending(space)[0], first);
}));

test('close-8, close-9 · finishing waits for pending decisions', () => withClose({}, async ({ browser, space }) => {
  const head = latest(space);
  await publish(browser);
  await ready(browser);
  await accept(browser, rootTarget);
  await waitForText(browser, '1 de 2 aceptadas');
  await finish(browser);
  await waitForText(browser, 'Para guardar el cierre, acepta o rechaza las propuestas pendientes.');
  assert.equal(latest(space), head);
  assert.deepEqual(statuses(space), ['accepted', 'pending']);
  await accept(browser, stateTarget);
  await waitForText(browser, '2 de 2 aceptadas');
  await finish(browser);
  await waitForExit(browser);
  assertVersion(space, head);
}));

test('close-9 · «Ahora no», pressed once while a decision is on its way, leaves when it is saved', () => withClose({}, async ({ browser, space }) => {
  await publish(browser);
  await ready(browser);
  await slow(browser, 'decide_cycle_close', 1500);
  await accept(browser, rootTarget);
  await eventually(() => answersHeld(browser), Boolean, { interval: 20, message: 'the decision on its way' });
  await page(browser, 'click', 'Ahora no');
  await waitForExit(browser);
  assert.deepEqual(statuses(space), ['accepted', 'pending']);
}));

test('close-9 · a decision refused after «Ahora no» keeps the close open and says why on its card', () => withClose({}, async ({ browser, space }) => {
  await publish(browser);
  await ready(browser);
  writeFileSync(path.join(space, WHERE), whereWeAreFile('Nora quema las cartas.'));
  await slow(browser, 'decide_cycle_close', 1500);
  await accept(browser, stateTarget);
  await eventually(() => answersHeld(browser), Boolean, { interval: 20, message: 'the decision on its way' });
  await page(browser, 'click', 'Ahora no');
  await waitForText(browser, 'El texto cambió desde esta propuesta; no se ha aplicado.');
  assert.deepEqual(statuses(space), ['pending', 'pending']);
}));

test('close-9 · a finish that fails after «Ahora no» keeps the close open and says so', () => withClose({}, async ({ browser, space }) => {
  await publish(browser);
  await ready(browser);
  await applyBoth(browser, space);
  await refuseNext(browser, 'finish_cycle_close');
  await slow(browser, 'finish_cycle_close', 1500);
  await finish(browser);
  await eventually(() => answersHeld(browser), Boolean, { interval: 20, message: 'the version on its way' });
  await page(browser, 'click', 'Ahora no');
  await waitForText(browser, 'No se pudo guardar la versión.');
}));

for (const edited of [false, true]) {
  test(`close-${edited ? '6' : '4'} · Where we are preserves its front matter`, () => withClose({}, async ({ browser, space }) => {
    await publish(browser);
    await ready(browser);
    const before = splitBranch(bytes(space, WHERE));
    const expected = edited ? TEXT.replace('asomar', 'salir') : TEXT;
    if (edited) {
      await action(browser, 'Editar', stateTarget);
      const input = await browser.$('vv-cycle-close ki-textarea').shadow$('textarea');
      await input.setValue(expected);
    }
    await accept(browser, stateTarget);
    await waitForText(browser, '1 de 2 aceptadas');
    assert.equal(text(space, WHERE), before.frontMatter + before.body.replace(OLDER_TEXT, expected));
    const [decision] = decisions(space);
    assert.deepEqual([decision.kind, decision.target, decision.proposedBy, decision.provider, decision.decidedBy, decision.proposal, decision.edited], [
      'acceptClose', 'where-we-are.md', 'ai', 'claude', 'author', expected, edited,
    ]);
    assert.equal(decision.originalProposal, edited ? TEXT : undefined);
  }));
}

for (const reason of ['Todavía no lo ha visto', '']) {
  test(`close-${reason ? '5' : '17'} · rejection records ${reason ? 'the author’s reason' : 'no reason'}`, () => withClose({}, async ({ browser, space }) => {
    await publish(browser);
    await ready(browser);
    const before = authorFiles(space);
    await action(browser, 'Rechazar', rootTarget);
    if (reason) await (await browser.$('vv-cycle-close ki-textarea').shadow$('textarea')).setValue(reason);
    await action(browser, 'Rechazar', rootTarget);
    await waitForText(browser, 'Rechazada');
    assert.deepEqual(authorFiles(space), before);
    const [decision] = decisions(space);
    assert.deepEqual([decision.kind, decision.proposedBy, decision.provider, decision.decidedBy, decision.reason ?? null], ['rejectClose', 'ai', 'claude', 'author', reason || null]);
  }));
}

test('close-19 · a stale proposal stays pending and leaves the outside edit and log alone', () => withClose({}, async ({ browser, space }) => {
  await publish(browser);
  await ready(browser);
  const changed = whereWeAreFile('Nora quema las cartas.');
  writeFileSync(path.join(space, WHERE), changed);
  await accept(browser, stateTarget);
  await waitForText(browser, 'El texto cambió desde esta propuesta; no se ha aplicado.');
  assert.equal(text(space, WHERE), changed);
  assert.deepEqual(statuses(space), ['pending', 'pending']);
  assert.deepEqual(decisions(space), []);
}));

const assertVersion = (space, head) => {
  assert.equal(git(space, 'log', '-1', '--format=%s%n%an <%ae>').trim(), `${CLOSE_PART_2}\n${account}`);
  assert.equal(git(space, 'rev-list', '--count', `${head.trim()}..HEAD`).trim(), '1');
  const files = git(space, 'diff-tree', '--no-commit-id', '--name-only', '-r', 'HEAD').trim().split('\n');
  for (const file of [PART_2, ROOT_FILE, WHERE, DECISIONS]) assert.ok(files.includes(file), file);
  assert.ok(files.every((file) => file.startsWith(`${WORK}/`) && !file.includes('index.sqlite')), files.join('\n'));
};

test('close-8, close-20 · only Tidewater joins the named version and other staging survives', () => withClose({}, async ({ browser, space }) => {
  writeFileSync(path.join(space, '.git/info/exclude'), '\n.vivarium/\n', { flag: 'a' });
  writeFileSync(path.join(space, ROOT_FILE), '\nNota del autor.\n', { flag: 'a' });
  git(space, 'add', ROOT_FILE);
  // What another program wrote goes into a version of its own once it has been quiet: only then does the count of the close's begin.
  await eventually(() => git(space, 'log', '-1', '--format=%s').trim(), (last) => last === 'Cambio hecho fuera de Vivarium', { message: 'her note in a version' });
  await publish(browser);
  await ready(browser);
  await applyBoth(browser, space);
  const head = latest(space);
  cpSync(path.join(space, WORK), path.join(space, 'saltmarsh'), { recursive: true, filter: (file) => !file.includes('.vivarium') });
  git(space, 'add', 'saltmarsh');
  git(space, 'commit', '-qm', 'Prepare another work', '--only', '--', 'saltmarsh');
  const before = latest(space);
  assert.notEqual(before, head);
  const staged = PART_1.replace(WORK, 'saltmarsh');
  const unstaged = WHERE.replace(WORK, 'saltmarsh');
  writeFileSync(path.join(space, staged), 'Una nota.\n', { flag: 'a' });
  git(space, 'add', staged);
  writeFileSync(path.join(space, unstaged), whereWeAreFile('Edición en curso.'));
  writeFileSync(path.join(space, 'notas.md'), 'Idea suelta');
  const outside = Object.fromEntries(Object.entries(authorFiles(space)).filter(([name]) => !name.startsWith(WORK)));
  await finish(browser);
  await waitForExit(browser);
  assertVersion(space, before);
  assert.equal(git(space, 'show', `HEAD:${ROOT_FILE}`), text(space, ROOT_FILE));
  assert.equal(git(space, 'show', `HEAD:${DECISIONS}`), text(space, DECISIONS));
  assert.deepEqual(Object.fromEntries(Object.entries(authorFiles(space)).filter(([name]) => !name.startsWith(WORK))), outside);
  assert.equal(git(space, 'diff', '--cached', '--name-only').trim(), staged);
  assert.equal(git(space, 'diff', '--name-only').trim(), unstaged);
  assert.deepEqual(git(space, 'status', '--porcelain').trimEnd().split('\n').sort(), [` M ${unstaged}`, `M  ${staged}`, '?? notas.md'].sort());
}));

for (const point of ['before', 'after']) {
  test(`close-${point === 'before' ? '21' : '26'} · finishing recovers after interruption ${point} the named version`, async () => {
    const hold = mkdtempSync(path.join(tmpdir(), 'vivarium-close-hold-'));
    const mark = path.join(hold, point);
    try {
      await withClose({ env: { VIVARIUM_DEBUG_CLOSE_HOLD: mark } }, async ({ app, browser, space, restart }) => {
        await publish(browser);
        await ready(browser);
        await applyBoth(browser, space);
        const head = latest(space);
        await finish(browser);
        await eventually(() => existsSync(mark), Boolean, { message: `finish holding ${point} the commit` });
        assert.ok(existsSync(path.join(space, '.git/index.lock')));
        const interruptedHead = latest(space);
        assert.equal(interruptedHead === head, point === 'before');
        await app.crash();
        writeFileSync(`${mark}.released`, '');
        const next = await restart({ crashed: true });
        await reopen(next);
        await finish(next);
        await waitForExit(next);
        assertVersion(space, head);
        if (point === 'after') assert.equal(latest(space), interruptedHead);
        assert.equal(git(space, 'status', '--porcelain'), '');
        // The close's records are in its own version, and the interrupted finish wrote its journal entry once.
        const journals = readdirSync(path.join(space, WORK, '.vivarium/agent/journal'));
        assert.equal(journals.length, 1);
        assert.equal(text(space, `${WORK}/.vivarium/agent/journal/${journals[0]}`).split('· part closed').length - 1, 1);
        assert.ok(git(space, 'diff', '--name-only', head.trim(), 'HEAD').split('\n').includes(`${WORK}/.vivarium/agent/outcomes.jsonl`));
        const resumed = await restart({ resume: true });
        await openWork(resumed);
        await waitForText(resumed, 'escrito al cerrar el ciclo, hoy');
      });
    } finally {
      rmSync(hold, { recursive: true, force: true });
    }
  });
}

test('close-8 · finishing part III keeps a deferred close out of its version', () => withClose({}, async ({ browser, space, claude }) => {
  const part3 = PART_2.replace('part-2.md', 'part-3.md');
  const close3 = CLOSE_FILE.replace('part-2.md', 'part-3.md');
  const draft = text(space, PART_2).replace('x-vivarium-order: 2', 'x-vivarium-order: 3');
  writeFileSync(path.join(space, part3), draft);
  git(space, 'add', part3);
  git(space, 'commit', '-qm', 'Prepare part III');
  const head = latest(space).trim();
  const root = text(space, ROOT_FILE);
  await publish(browser);
  await ready(browser);
  await accept(browser, rootTarget);
  await waitForText(browser, '1 de 2 aceptadas');
  await later(browser);
  await waitForExit(browser);

  claude.set('connected', 'close-third', undefined, part3.slice(WORK.length + 1));
  await closeWork(browser);
  await openWork(browser);
  await expandAll(browser);
  await openBranch(browser, 'Parte (III)');
  await page(browser, 'click', 'Marcar como publicada', 'titleBar');
  await waitForText(browser, '¿Marcar la parte (III) como publicada?', 'topDialog');
  await pressConfirm(browser);
  await ready(browser);
  await accept(browser, rootTarget);
  await waitForText(browser, '1 de 2 aceptadas');
  await action(browser, 'Rechazar', stateTarget);
  await action(browser, 'Rechazar', stateTarget);
  await waitForText(browser, 'Rechazada');
  const finish3 = 'Terminar y guardar «Ciclo cerrado: capítulo 5, parte III»';
  await page(browser, 'click', finish3);
  await waitForExit(browser);

  // A8 (owner decision of 2026-12-11): the version also holds the pre-images that let each acceptance be taken back.
  const changed = git(space, 'diff', '--name-only', head, 'HEAD').trim().split('\n').sort();
  assert.ok(changed.some((name) => name.includes('.vivarium/proposals/undo/')));
  // The records the close wrote (what became of each proposal, and the day's journal) belong to the close's own version.
  const recorded = changed.filter((name) => name.startsWith(`${WORK}/.vivarium/agent/`));
  assert.deepEqual(recorded.map((name) => name.replace(/\d{4}-\d{2}-\d{2}/, 'DAY')), [`${WORK}/.vivarium/agent/journal/DAY.md`, `${WORK}/.vivarium/agent/outcomes.jsonl`]);
  assert.deepEqual(changed.filter((name) => !name.includes('.vivarium/proposals/undo/') && !recorded.includes(name)), [part3, close3, ROOT_FILE, DECISIONS].sort());
  assert.equal(git(space, 'show', `HEAD:${ROOT_FILE}`), root.replace('Sin cambios.', 'Sin cambios.\n\nIris vuelve al muelle.'));
  assert.ok(text(space, ROOT_FILE).includes(FACT));
  const log = git(space, 'show', `HEAD:${DECISIONS}`).trim().split('\n').map(JSON.parse);
  assert.deepEqual(log.map(({ branch }) => branch), [part3, part3].map((file) => file.slice(WORK.length + 1)));

  await openBranch(browser, 'Parte (II)');
  await reopen(browser);
  await waitForText(browser, '1 de 2 aceptadas');
  await accept(browser, stateTarget);
  await waitForText(browser, '2 de 2 aceptadas');
  await finish(browser);
  await waitForExit(browser);
  assert.equal(git(space, 'show', `HEAD:${ROOT_FILE}`), text(space, ROOT_FILE));
  assert.equal(git(space, 'show', `HEAD:${DECISIONS}`), text(space, DECISIONS));
  assert.equal(git(space, 'status', '--porcelain'), '');
}));

test('close-9 · quitting versions other parts while a close is deferred', () => withClose({}, async ({ browser, space, restart }) => {
  const head = latest(space).trim();
  await publish(browser);
  await ready(browser);
  await accept(browser, rootTarget);
  await waitForText(browser, '1 de 2 aceptadas');
  await later(browser);
  await waitForExit(browser);

  await openBranch(browser, 'Parte (I)');
  // Corrected for pubstate-11 and pubstate-9 (published text is locked until the author unlocks it, and the unlock is recorded).
  await page(browser, 'click', 'Editar igualmente', 'editor');
  await eventually(() => page(browser, 'editor'), (editor) => editor.blocks.some((block) => block.editable), { message: 'the unlocked text' });
  await sleep(400);
  const edit = ' Las gaviotas volvieron.';
  await typeAtEnd(browser, -1, edit);
  const saved = await eventually(() => text(space, PART_1), (source) => source.includes(edit));
  // 13 December (PropBarra `publicada`): a published part's bar has no «Comprobar»; the author checks it from the macOS menu.
  await reviewFromMenu(browser);
  await restart({ quit: true });

  assert.equal(git(space, 'log', '-1', '--format=%s').trim(), 'Automática');
  // Corrected for E71 (P16): what changes in a published part is kept in «Revisiones», so its page goes in the same version.
  const [revision, ...rest] = git(space, '-c', 'core.quotePath=false', 'diff', '--name-only', head, 'HEAD').trim().split('\n')
    .sort((one, other) => Number(other.includes('/notebook/revisions/')) - Number(one.includes('/notebook/revisions/')));
  assert.match(revision, new RegExp(`^${WORK}/notebook/revisions/[^/]+\\.md$`));
  assert.deepEqual(rest.sort(), [PART_1, DECISIONS].sort());
  assert.equal(git(space, 'show', `HEAD:${PART_1}`), saved);
  const log = git(space, 'show', `HEAD:${DECISIONS}`).trim().split('\n').map(JSON.parse);
  // Corrected for pubstate-9: unlocking the published part is recorded before the check.
  assert.deepEqual(log.map(({ kind, branch }) => [kind, branch]), [['unlock', PART_1.slice(WORK.length + 1)], ['check', PART_1.slice(WORK.length + 1)]]);
}));

test('close-6 · editing one word keeps the other words of a multiline proposal, with the line breaks of its file', () => {
  // The file ends its lines with CRLF and the assistant proposes bare newlines, which is also what the field gives back.
  const crlf = (space) => writeFileSync(path.join(space, WHERE), whereWeAreFile(OLDER_TEXT).replaceAll('\n', '\r\n'));
  return withClose({ review: 'close-crlf', prepare: crlf }, async ({ browser, space }) => {
    const before = text(space, WHERE);
    await publish(browser);
    await ready(browser);
    await action(browser, 'Editar', stateTarget);
    await browser.execute(() => {
      const input = document.querySelector('vv-cycle-close ki-textarea').shadowRoot.querySelector('textarea');
      const start = input.value.indexOf('asomar');
      input.setRangeText('salir', start, start + 'asomar'.length);
      input.dispatchEvent(new Event('input', { bubbles: true, composed: true }));
    });
    await accept(browser, stateTarget);
    await waitForText(browser, '1 de 2 aceptadas');
    const written = 'Nora no suelta las cartas;\r\nIris ha visto el cordel salir\r\ndel abrigo.';
    const after = text(space, WHERE);
    assert.equal(after, before.replace(OLDER_TEXT, written));
    assert.equal(after.split('\r\n').length, after.split('\n').length, 'every line still ends in CRLF');
    assert.equal(decisions(space)[0].proposal, written);
    assert.equal(decisions(space)[0].edited, true);
  });
});
