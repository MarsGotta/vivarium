// Assumed choices of phase 1 of the agent layer: the engine assembles what the team receives in every chat turn from
// the author's own files, tells it where she is, and shows her all of it in a panel where she writes and deletes.
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { fakeClaude, waitForText } from '../support/claude-review.mjs';
import { openComments } from '../support/review-comments.mjs';
import { makeChatSpace, sendChat } from '../support/chat.mjs';
import { installCodex, openSection } from '../support/settings.mjs';
import { removeSpace, snapshot } from '../support/space.mjs';
import { eventually, page, waitForLibrary } from '../support/ui.mjs';

const AGENT = '.vivarium/agent';
const LONG = 'Cuando revisa, quiere que se le pregunte primero qué pretendía con el pasaje. '.repeat(3);

const put = (space, relative, text) => {
  mkdirSync(path.dirname(path.join(space, relative)), { recursive: true });
  writeFileSync(path.join(space, relative), text);
};

/** Her files for the team, as an author who has written some of them would have left them. */
function seedLayers(space) {
  put(space, `${AGENT}/identity.md`, 'Somos el equipo de Marisa.\n');
  put(space, `${AGENT}/author.md`, LONG);
  put(space, `${AGENT}/settings.json`, JSON.stringify({ version: 1, caps: { author: 100 } }));
  put(space, `${AGENT}/memory.md`, '- [Cierre con gesto](memory/cierre.md) — acuerdo\n');
  put(space, `${AGENT}/memory/cierre.md`, '---\ntype: agreement\nstatus: accepted\nmodified: 2026-12-12\n---\nCerrar las escenas con un gesto, no con una idea.\n');
  put(space, `tidewater/${AGENT}/work.md`, 'En esta novela Iris no miente.\n');
  put(space, `tidewater/${AGENT}/memory.md`, '- [El faro](memory/faro.md)\n');
}

const agentFiles = (space) => Object.fromEntries(Object.entries(snapshot(space)).filter(([name]) => name.includes(`${AGENT}/`)));

async function withChat({ seed = false, models, review = 'success' }, body) {
  const space = makeChatSpace([['skills', 'skills']]);
  if (seed) seedLayers(space);
  if (models) put(space, '.vivarium/space.json', JSON.stringify({ models }));
  const claude = fakeClaude({ review });
  const codex = models ? installCodex(claude, 'connected', [], { answer: 'Codex lo ha leído.' }) : null;
  let app;
  try {
    app = await launchApp(space, { env: claude.env });
    await openComments(app.browser);
    await page(app.browser, 'click', 'Chat', 'panel');
    await waitForText(app.browser, 'Nueva conversación', 'panel');
    await body(app.browser, space, claude, codex);
  } catch (error) {
    if (claude.saw('error')) throw new Error(claude.read('error'), { cause: error });
    throw error;
  } finally {
    await app?.close();
    claude.close();
    removeSpace(space);
  }
}

const memoryRows = (browser) => browser.execute(() => [...document.querySelectorAll('vv-memory-pieces .piece')].map((row) => ({
  name: row.querySelector('.name').textContent.trim(),
  meta: row.querySelector('.about .vv-meta')?.textContent.replace(/\s+/g, ' ').trim() ?? '',
  cut: row.querySelector('.cut')?.textContent.trim() ?? null,
  button: row.querySelector('ki-button')?.textContent.trim() ?? null,
})));

const clickIn = (browser, selector, label) => browser.execute((css, text) => {
  const found = [...document.querySelectorAll(css)].find((item) => item.textContent.trim() === text);
  if (!found) throw new Error(`no ${css} called ${text}`);
  found.click();
}, selector, label);

const openMemory = async (browser) => {
  await browser.execute(() => document.querySelector('#chat-memory').click());
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-memory-pieces .piece'))), Boolean, { message: 'the memory panel with its pieces' });
};

const typeInto = (browser, text) => browser.execute((value) => {
  const field = document.querySelector('vv-memory-document ki-textarea').shadowRoot.querySelector('textarea');
  field.focus();
  field.value = value;
  field.dispatchEvent(new Event('input', { bubbles: true, composed: true }));
}, text);

test('agent-layer-1, agent-layer-2, agent-layer-3 · a chat turn carries her files as the system prompt and «dónde estás» as the start of the message, and creates nothing but the journal', () =>
  withChat({}, async (browser, space, claude) => {
    const before = agentFiles(space);
    await sendChat(browser, '¿Qué falla en esta escena?');
    await waitForText(browser, 'La campana marca la salida.', 'panel');
    const system = claude.read('chat-system');
    assert.match(system, /^These pages are put together by Vivarium for every turn\./);
    assert.match(system, /## The editorial team\n# El equipo editorial/, 'with no identity of hers, the app\'s one');
    assert.doesNotMatch(system, /## The author, in her own words/, 'what she has not written is not sent');
    assert.match(system, /## Her skills\nThe author keeps skills/);
    const message = claude.read('chat-message');
    assert.match(message, /^Where you are, worked out by Vivarium for this message:\n- Work: tidewater\n- Branch: Parte \(II\) \(id /);
    assert.match(message, /\n- Open panel: chat\n/);
    assert.match(message, /\n- Open threads of the story: /);
    assert.match(message, /\n- Roots this part names: .+/);
    assert.match(message, /You are a Spanish-language editorial conversation partner/);
    const kept = Object.fromEntries(Object.entries(agentFiles(space)).filter(([name]) => !name.includes('/journal/') && !name.endsWith('tidewater/.vivarium/agent/')));
    assert.deepEqual(kept, before, 'a turn writes nothing of her layer but the engine\'s journal');
    assert.equal(existsSync(path.join(space, AGENT)), false, 'and creates no folder for it');
  }));

test('agent-layer-1, agent-layer-2, agent-layer-4 · her identity replaces the app\'s, her text and her work\'s add to it, and a piece over its cap is cut and says so', () =>
  withChat({ seed: true }, async (browser, space, claude) => {
    await sendChat(browser, '¿Qué falla en esta escena?');
    await waitForText(browser, 'La campana marca la salida.', 'panel');
    const system = claude.read('chat-system');
    assert.match(system, /## The editorial team\nSomos el equipo de Marisa\./);
    assert.doesNotMatch(system, /El equipo editorial/);
    assert.match(system, new RegExp(`## The author, in her own words\\n${LONG.slice(0, 100).trimEnd()}\\n\\[This piece is longer than its limit and is cut here\\.\\]`));
    assert.doesNotMatch(system, new RegExp(LONG.slice(0, 101).replace(/[.*+?^${}()|[\]\\]/g, '\\$&')), 'only the first 100 characters of her text went');
    assert.match(system, /## This work, in her own words\nEn esta novela Iris no miente\./);
    assert.match(system, /an index: open one with read_memory\)\n- \[Cierre con gesto\]\(memory\/cierre\.md\)/);
    assert.match(system, /in this work \(an index[^\n]*\n- \[El faro\]\(memory\/faro\.md\)/);
    assert.ok(system.indexOf('Somos el equipo') < system.indexOf('Iris no miente') && system.indexOf('Iris no miente') < system.indexOf('Cierre con gesto'));
  }));

test('agent-layer-3, agent-layer-5, agent-layer-6 · the memory panel lists each piece with its size, origin and cut, and shows what the last turn sent', () =>
  withChat({ seed: true }, async (browser, space, claude) => {
    await sendChat(browser, '¿Qué falla en esta escena?');
    await waitForText(browser, 'La campana marca la salida.', 'panel');
    await openMemory(browser);
    const rows = await memoryRows(browser);
    const names = rows.map(({ name }) => name);
    assert.deepEqual(names.slice(0, 6), [
      'Identidad del equipo', 'Sobre ti', 'Sobre esta obra', 'Recuerdos de tu espacio', 'Recuerdos de esta obra', 'Tus skills',
    ]);
    const byName = Object.fromEntries(rows.slice(0, 6).map((row) => [row.name, row]));
    assert.match(byName['Identidad del equipo'].meta, /^Tu espacio · \d+ de 2\.?500 caracteres$/);
    assert.match(byName['Sobre ti'].meta, new RegExp(`^Tu espacio · ${LONG.length} de 100 caracteres$`));
    assert.equal(byName['Sobre ti'].cut, `Recortado: se envían los primeros 100 de ${LONG.length} caracteres.`);
    assert.equal(byName['Sobre esta obra'].meta.startsWith('Esta obra · 31 de 2'), true);
    assert.equal(byName['Identidad del equipo'].button, 'Editar');
    // What the last turn sent, with the text of «dónde estás».
    const sent = await browser.execute(() => ({
      where: document.querySelector('vv-memory-panel .where')?.textContent ?? '',
      material: document.querySelector('vv-memory-panel .material')?.textContent.trim() ?? '',
      heading: [...document.querySelectorAll('vv-memory-panel .vv-eyebrow')].map((item) => item.textContent.trim()),
    }));
    assert.deepEqual(sent.heading, ['Lo que recibe el equipo', 'Lo que se envió en el último mensaje', 'Recuerdos']);
    assert.match(sent.where, /^Where you are, worked out by Vivarium for this message:/);
    assert.equal(sent.where.trim(), claude.read('chat-message').split('\n\nVivarium has already read this for you')[0].trim(), 'it is what the message started with');
    assert.equal(sent.material, 'Parte (II) · Contexto de la tarea', 'and what of the work went with it');
    const memories = await browser.execute(() => [...document.querySelectorAll('vv-memory-list .piece .name')].map((item) => item.textContent.trim()));
    assert.deepEqual(memories, ['Cierre con gesto']);
  }));

test('agent-layer-5 · she writes her identity in the panel and it is her file, versioned, and the next turn sends it', () =>
  withChat({ seed: true }, async (browser, space, claude) => {
    await openMemory(browser);
    await browser.execute(() => [...document.querySelectorAll('vv-memory-pieces .piece')]
      .find((row) => row.querySelector('.name').textContent.trim() === 'Sobre esta obra').querySelector('ki-button').click());
    await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-memory-document ki-textarea'))), Boolean, { message: 'the editor of her text' });
    await typeInto(browser, 'En esta novela Iris no miente y Nora calla.\n');
    await clickIn(browser, 'vv-memory-document ki-button', 'Guardar');
    await eventually(() => readFileSync(path.join(space, `tidewater/${AGENT}/work.md`), 'utf8'), (text) => text.includes('Nora calla'), { message: 'her text in her file' });
    assert.equal(readFileSync(path.join(space, `tidewater/${AGENT}/work.md`), 'utf8'), 'En esta novela Iris no miente y Nora calla.\n');
    await eventually(() => memoryRows(browser), (rows) => rows.some(({ name, meta }) => name === 'Sobre esta obra' && meta.includes('44 de')), { message: 'the panel read again' });
    await clickIn(browser, 'vv-memory-panel ki-button', 'Volver al chat');
    await sendChat(browser, 'Otra pregunta');
    await eventually(() => claude.saw('chat-system') && claude.read('chat-system').includes('Nora calla'), Boolean, { message: 'the next turn carries it' });
  }));

test('agent-layer-5 · she opens a memory, is asked before it goes, and deleting it takes its line out of the index', () =>
  withChat({ seed: true }, async (browser, space) => {
    await openMemory(browser);
    await browser.execute(() => [...document.querySelectorAll('vv-memory-list .piece')][0].querySelector('ki-button').click());
    await eventually(() => browser.execute(() => document.querySelector('vv-memory-reader .text')?.textContent ?? ''), (text) => text.includes('con un gesto'), { message: 'the memory read as its file holds it' });
    await clickIn(browser, 'vv-memory-reader ki-button', 'Borrar');
    assert.equal(existsSync(path.join(space, `${AGENT}/memory/cierre.md`)), true, 'asking is not deleting');
    await clickIn(browser, 'vv-memory-reader ki-button', 'Conservarlo');
    await clickIn(browser, 'vv-memory-reader ki-button', 'Borrar');
    await clickIn(browser, 'vv-memory-reader ki-button', 'Borrar el recuerdo');
    await eventually(() => existsSync(path.join(space, `${AGENT}/memory/cierre.md`)), (there) => !there, { message: 'her memory deleted' });
    await eventually(() => readFileSync(path.join(space, `${AGENT}/memory.md`), 'utf8'), (text) => text === '', { message: 'its line taken out of the index' });
    await eventually(() => browser.execute(() => document.querySelector('vv-memory-panel')?.textContent ?? ''), (text) => text.includes('Todavía no hay recuerdos guardados.'), { message: 'the empty list, said calmly' });
  }));

test('agent-layer-4 · settings that do not validate are said calmly, the defaults hold and the file is left as it was', () => {
  return withChat({}, async (browser, space) => {
    put(space, `${AGENT}/settings.json`, '{"version":1,"caps":{"author":"muchos"}}');
    await openMemory(browser);
    await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-memory-panel ki-alert')].map((alert) => alert.textContent.trim())),
      (alerts) => alerts.length === 1, { message: 'one notice' });
    const text = await browser.execute(() => document.querySelector('vv-memory-panel ki-alert').textContent.trim());
    assert.match(text, /^\.vivarium\/agent\/settings\.json \(Tu espacio\) no se puede usar tal como está, así que el equipo sigue con los valores de serie\./);
    assert.equal(readFileSync(path.join(space, `${AGENT}/settings.json`), 'utf8'), '{"version":1,"caps":{"author":"muchos"}}');
  });
});

test('agent-layer-1, agent-layer-8 · Codex gets the same stable layer as developer instructions, always without memories and hooks', () =>
  withChat({ seed: true, models: { chat: 'codex' } }, async (browser, space, claude, codex) => {
    await sendChat(browser, '¿Qué falla en esta escena?');
    await waitForText(browser, 'Codex lo ha leído.', 'panel');
    const instructions = codex.instructions();
    assert.match(instructions, /^These pages are put together by Vivarium for every turn\./);
    assert.match(instructions, /## The editorial team\nSomos el equipo de Marisa\./);
    assert.match(instructions, /## This work, in her own words\nEn esta novela Iris no miente\./);
    const prompt = codex.prompt();
    assert.match(prompt, /^Where you are, worked out by Vivarium for this message:/);
    assert.doesNotMatch(prompt, /Somos el equipo de Marisa/, 'the stable pieces are not in the message');
    const args = codex.args();
    for (const feature of ['memories', 'hooks']) assert.equal(args[args.indexOf(feature) - 1], '--disable', feature);
    assert.ok(args.includes('skills.bundled.enabled=false'));
    assert.equal(args.filter((arg) => arg.startsWith('developer_instructions=')).length, 0, 'the layer is not on the command line');
    assert.equal(args.at(-1), '-', 'nor is her message: both are read from stdin');
    assert.ok(args.every((arg) => !arg.includes('Somos el equipo de Marisa')));
  }));

for (const [review, why] of [['chat-foreign-tool', 'a tool that is not Vivarium\'s'], ['chat-foreign-server', 'another MCP server'], ['chat-plugin', 'a plugin']]) {
  test(`agent-layer-7 · a Claude Code that starts with ${why} is stopped before it is asked anything, and the author is told calmly`, () =>
    withChat({ review }, async (browser, space, claude) => {
      await sendChat(browser, '¿Qué falla en esta escena?');
      await waitForText(browser, 'Claude Code arrancó con algo que Vivarium no le había dado, así que la respuesta se ha parado. Tu texto no ha cambiado.', 'panel');
      await eventually(() => claude.saw('refused-init'), Boolean, { message: 'the fake recording the refused launch' });
      assert.ok(!claude.saw('chat-message'), 'the model was never given the message');
      assert.deepEqual(await page(browser, 'shownWords', 'panel').then((words) => words.filter((word) => word.includes('Reintentar'))), ['Reintentar']);
    }));
}

test('agent-layer-5 · Ajustes shows the space\'s own layer: its pieces, its identity and its memories, and writes only there', async () => {
  const space = makeChatSpace([['skills', 'skills']]);
  seedLayers(space);
  let app;
  try {
    app = await launchApp(space);
    await waitForLibrary(app.browser);
    await openSection(app.browser, 'Memoria del equipo', 'Lo que recibe el equipo');
    const rows = await memoryRows(app.browser);
    assert.deepEqual(rows.slice(0, 4).map(({ name }) => name), ['Identidad del equipo', 'Sobre ti', 'Recuerdos de tu espacio', 'Tus skills']);
    const headings = await app.browser.execute(() => [...document.querySelectorAll('vv-memory-panel .vv-eyebrow')].map((item) => item.textContent.trim()));
    assert.deepEqual(headings, ['Lo que recibe el equipo', 'Recuerdos'], 'with no work open there is no «último mensaje»');
    // REVISION2 S65: «Por revisar» comes first now, as MemoriaEquipo draws it; the identity is the first piece of what the team receives.
    assert.ok(await app.browser.execute(() => Boolean(document.querySelector('vv-memory-tray-entry section'))), '«Por revisar» in Ajustes');
    // REVISION4 U33: with nothing to review, Ajustes offers no «Abrir» (MemoriaEquipo); the main window keeps the way in.
    assert.equal(await app.browser.execute(() => document.querySelector('vv-memory-tray-entry #memory-tray-open')), null, 'no «Abrir» for an empty tray');
    await app.browser.execute(() => [...document.querySelectorAll('vv-memory-pieces .piece')]
      .find((row) => row.querySelector('.name').textContent.trim() === 'Identidad del equipo').querySelector('ki-button').click());
    await eventually(() => app.browser.execute(() => Boolean(document.querySelector('vv-memory-document ki-textarea'))), Boolean, { message: 'the editor' });
    await typeInto(app.browser, 'Somos el equipo de Marisa y de Iris.\n');
    await clickIn(app.browser, 'vv-memory-document ki-button', 'Guardar');
    await eventually(() => readFileSync(path.join(space, `${AGENT}/identity.md`), 'utf8'), (text) => text.includes('de Iris'), { message: 'her identity kept' });
    assert.equal(existsSync(path.join(space, `tidewater/${AGENT}/work.md`)), true);
    assert.equal(readFileSync(path.join(space, `tidewater/${AGENT}/work.md`), 'utf8'), 'En esta novela Iris no miente.\n', 'the work\'s own file is untouched');
  } finally {
    await app?.close();
    removeSpace(space);
  }
});
