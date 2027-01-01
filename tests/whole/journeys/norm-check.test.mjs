// gdd:norm-1, norm-2, norm-3, norm-4 (@property), norm-5, norm-6, norm-7 (@property), norm-8, norm-10,
// norm-11, norm-12, norm-13, norm-14 — «Revisar» finds the norm slips of a part without any AI and "Arreglar" fixes
// them in one change the author can undo, only on the text the check read.
// (norm-9, the look of the check panel, is judged by tests/whole/design/norm-check-panel.test.mjs.)
//
// The part is the one the author sees: the app is started on a prepared space whose part 2 is a fixture
// of fixtures/norm-check, the author presses the title bar's «Revisar», and everything is read where the
// scenario says it appears: the lines of «Al momento», the marks drawn in the editor's text, and the
// bytes of the files of the space. The expected bytes after a fix are written here, slip by slip, from
// the fixture's own text; nothing in this file reads the product's rules.
//
// Corrected on 24 December 2026, when «Revisar» and «Comprobar» became one: the panel counts what it found in each row
// («Rayas y comillas · 3 avisos»), reads again by itself when the text is saved, and marks the words a dash opens.
//
// Corrected for copy-for-publishing, citing its copy-3 ("A check that finds nothing is recorded"): every check
// adds one dated entry to the work's decision log, tidewater/.vivarium/decisions.jsonl, which the prepared
// space does not hold. That file is the one thing a check may add to the space (norm-1's clause about the
// decision log, which copy-for-publishing's brief records as replaced), so every comparison of the whole
// space counts it besides the part the scenario lets change.
import assert from 'node:assert/strict';
import { appendFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { assertSameBytes, seeded } from '../support/bytes.mjs';
import {
  COPY,
  assertMarks,
  assertNoMarks,
  blocksOf,
  fakeAgents,
  fixtureBytes,
  makeNormSpace,
  offersFix,
  openPart2,
  panelControls,
  panelWords,
  pressReview,
  pressInPanel,
  replaceOnce,
  slipsOf,
  waitForLine,
  waitForResult,
  waitForSlips,
  watchAgentProcesses,
} from '../support/norm.mjs';
import { CHAPTER_5, PART_2 } from '../support/paths.mjs';
import { bytes, git, removeSpace, snapshot, snapshotDiff } from '../support/space.mjs';
import { eventually, openBranch, page, typeAtEnd } from '../support/ui.mjs';

// ── The fixtures and what the check must make of them ──────────────────────────────────────────────

const ORIGINAL_2 = fixtureBytes('part-2.md');
const TEXT_2 = ORIGINAL_2.toString('utf8');
const fixAll = (source, pairs) => pairs.reduce((text, [from, to]) => replaceOnce(text, from, to), source);

// Part 2: two dialogue lines opening with "-" (each its own paragraph), one pair of straight quotes.
const FIXED_2 = Buffer.from(
  fixAll(TEXT_2, [
    ['\n-Esta noche no subo al faro, Iris.', '\n—Esta noche no subo al faro, Iris.'],
    ['\n- ¿Piensas quedarte callada', '\n—¿Piensas quedarte callada'],
    ['"el Faro"', '«el Faro»'],
  ]),
  'utf8',
);

const MARKS_2 = [
  { block: 'Esta noche no subo al faro', ctx: '-Esta noche no subo al faro, Iris.', required: [[0, 1]], allowed: [0, 34] },
  { block: '¿Piensas quedarte callada', ctx: '- ¿Piensas quedarte callada hasta que salga el ferry?', required: [[0, 2]], allowed: [0, 53] },
  { block: 'colgaba un cartel', ctx: '"el Faro"', required: [[0, 1], [8, 9]], allowed: [0, 9] },
];

const ORIGINAL_N3 = fixtureBytes('part-2-norm-3.md');
const FIXED_N3 = Buffer.from(
  fixAll(ORIGINAL_N3.toString('utf8'), [
    ['\n--No lo sé...\n', '\n—No lo sé…\n'],
    ['\n- ¿Vienes?\n', '\n—¿Vienes?\n'],
    ['La campana  sonó.', 'La campana sonó.'],
  ]),
  'utf8',
);
const MARKS_N3 = [
  { block: 'No lo sé', ctx: '--No lo sé...', required: [[0, 2]], allowed: [0, 13] },
  { block: 'No lo sé', ctx: 'sé...', required: [[2, 5]], allowed: [0, 5] },
  { block: '¿Vienes?', ctx: '- ¿Vienes?', required: [[0, 2]], allowed: [0, 10] },
  { block: 'campana', ctx: 'campana  sonó', required: [[7, 9]], allowed: [0, 13] },
];

const TYPED_11 = ' Y luego...';
const EXPECTED_11 = Buffer.from(replaceOnce(TEXT_2, 'a decir.\n', `a decir.${TYPED_11}\n`), 'utf8');
const MARK_11 = { block: 'Nora tardó en contestar', ctx: 'Y luego...', required: [[7, 10]], allowed: [2, 10] };

// ── Running one scenario ───────────────────────────────────────────────────────────────────────────

/** A prepared space and the app started on it; `body` gets what it needs and everything is closed after. */
async function session({ part2, extra, agents } = {}, body) {
  const space = makeNormSpace({ part2, extra });
  const fakes = agents ? fakeAgents(agents) : null;
  const watcher = fakes ? watchAgentProcesses(space) : null;
  const app = await launchApp(space, { env: fakes ? fakes.env : {} });
  try {
    await body({ space, app, browser: app.browser, fakes, watcher });
  } finally {
    if (watcher) await watcher.stop();
    await app.close();
    if (fakes) fakes.cleanup();
    removeSpace(space);
  }
}

/** Waits until `rel` holds exactly `expected`; fails naming the first difference. */
async function waitForBytes(space, rel, expected, what, timeout = 8000) {
  const deadline = Date.now() + timeout;
  let last = bytes(space, rel);
  while (Date.now() < deadline && !last.equals(expected)) {
    await sleep(100);
    last = bytes(space, rel);
  }
  assertSameBytes(last, expected, what);
}

const LOG = 'tidewater/.vivarium/decisions.jsonl';

/** What the space holds after a check changed `changed`: the same, and the decision log the check created. */
const withLog = (...changed) => [...changed, 'added tidewater/.vivarium/', `added ${LOG}`].join('\n');

/** The decision log's entries, each one JSON object with its date. */
function logEntries(space) {
  const source = bytes(space, LOG).toString();
  assert.ok(source.endsWith('\n'), 'each entry of the decision log ends in a newline');
  return source.slice(0, -1).split('\n').map((line) => {
    const entry = JSON.parse(line);
    assert.match(entry.date, /^\d{4}-\d{2}-\d{2}$/, 'each entry of the decision log holds its date');
    return entry;
  });
}

/** Part 2 open and saved; the space as it is, to compare with later. */
async function opened(browser, space) {
  await openPart2(browser);
  await sleep(2500);
  return { before: snapshot(space), commits: git(space, 'rev-list', '--count', 'HEAD') };
}

/** Presses «Revisar» and waits for the panel to count `slips` slips of the norm. */
async function check(browser, slips) {
  await pressReview(browser);
  return waitForSlips(browser, slips);
}

const noFix = async (browser, message) => assert.equal(await offersFix(browser), false, `${message}: the panel offers ${JSON.stringify((await panelControls(browser)).map((c) => c.text))}`);

// ── norm-1, norm-2, norm-10: the three slips of part 2, with no AI and with a silent one ───────────

test('norm-1 · «Revisar» on part 2 counts 3 slips of the norm, marks the three slips and leaves every file of the space as it was, the decision log aside', async () => {
  await session({}, async ({ space, browser }) => {
    const { before, commits } = await opened(browser, space);
    const status = await page(browser, 'shownText', 'statusBar');
    assert.ok(status.includes('Sin IA'), `no AI is connected: the status bar should say so, it says "${status}"`);

    await check(browser, 3);
    assertMarks(await blocksOf(browser), MARKS_2, 'the check marks the two dashes and the quotes of part 2, and nothing else');

    await sleep(3000); // anything the check writes of its own, at once or after a pause, is on disk by now
    assert.equal(snapshotDiff(before, snapshot(space)), withLog(), 'the check changed a file of the space other than the decision log');
    assert.deepEqual(
      logEntries(space).map(({ date, ...entry }) => entry),
      [{ branch: PART_2.slice('tidewater/'.length), kind: 'check', normWarnings: 3, consistency: false }],
      'the decision log holds exactly the check of part 2: its three norm warnings and no consistency pass',
    );
    assert.deepEqual(
      git(space, 'status', '--porcelain', '--untracked-files=all').split('\n').filter((line) => line !== '' && !line.endsWith(LOG)),
      [],
      'the check left uncommitted changes other than its entry in the decision log',
    );
    assert.equal(git(space, 'rev-list', '--count', 'HEAD'), commits, 'the check made a commit');
  });
});

test('norm-2 · with no AI connected the same check works and no agent process is started', async () => {
  await session({ agents: { signedIn: false } }, async ({ browser, fakes, watcher }) => {
    await openPart2(browser);
    await sleep(500);
    await check(browser, 3);
    await sleep(2500);
    assert.deepEqual(fakes.starts(), [], 'the check started a program called claude or codex');
    assert.deepEqual(await watcher.stop(), [], 'the app has a child process that looks like an agent');
  });
});

test('norm-10 · with a signed-in Claude Code that answers nothing the panel still counts the 3 slips, with the same marks', async () => {
  await session({ agents: { signedIn: true } }, async ({ browser, fakes, watcher }) => {
    await openPart2(browser);
    await sleep(500);
    await check(browser, 3);
    assertMarks(await blocksOf(browser), MARKS_2, 'the marks with a silent Claude Code are the marks with no AI');
    await sleep(2500);
    assert.deepEqual(fakes.starts(), [], 'the app looked for or started Claude Code');
    assert.deepEqual(await watcher.stop(), [], 'the app has a child process that looks like an agent');
  });
});

// ── norm-3: "--", "- ", three dots, a doubled space, and what is not a slip ───────────────────────────

test('norm-3 · the part with "--No lo sé...", "- ¿Vienes?" and "La campana  sonó." gets 4 warnings marked in the text, and its list, "---", emphasis, front matter and line break get none', async () => {
  await session({ part2: 'part-2-norm-3.md' }, async ({ browser }) => {
    await openPart2(browser);
    await sleep(500);
    await check(browser, 4);
    const blocks = await blocksOf(browser);
    assert.ok(blocks.some((b) => b.text.includes('velas')), 'the editor shows the list "- sal", "- velas"');
    assertMarks(blocks, MARKS_N3, 'the four slips are marked, and nothing else (neither "- sal" nor "- velas")');
  });
});

// ── norm-4 (@property): text that follows the norm raises no warning ────────────────────────────────

test('norm-4 · a part with "—" dialogue, incisos, "franco-alemán", «» quotes and "…" says «en orden» and marks nothing', async () => {
  await session({ part2: 'part-2-clean.md' }, async ({ browser }) => {
    await openPart2(browser);
    await sleep(500);
    await pressReview(browser);
    const { slips, words } = await waitForResult(browser);
    assert.equal(slips, 0, `the panel says ${JSON.stringify(words)}`);
    assertNoMarks(await blocksOf(browser), 'a part that follows the norm is marked');
    await noFix(browser, 'there is nothing to fix');
  });
});

const NAMES = ['Nora', 'Iris', 'Vance', 'Elena', 'Mateo', 'Ada'];
const PLACES = ['el faro', 'la lonja', 'el astillero', 'la ensenada', 'el rompeolas', 'la cofradía'];
const frontMatterOf = (order, label) =>
  `---\ntype: Branch\nx-vivarium-level: part\ntitle: "${label}"   # dos  espacios y "comillas" en la cabecera\nstatus: draft\nx-vivarium-order: ${order}\nx-otra-herramienta: { nota: "uno  dos" }\n---\n\n`;

/** Paragraphs that follow the norm, in other words each time; every one of the rule's cases is used by some variant. */
function cleanVariants(seed) {
  const random = seeded(seed);
  const pool = (n) => [
    `—¿Vienes a ${random.pick(PLACES)}? —preguntó ${random.pick(NAMES)} desde la puerta, y bajó la escalera.`,
    `—Lo sé —dijo ${random.pick(NAMES)}—. Pero no me iré hoy.`,
    `Era un acuerdo teórico-práctico entre ${random.pick(PLACES)} y el pueblo, firmado hacía años.`,
    `Los franco-alemanes llegaron a ${random.pick(PLACES)} con un ex-marinero a bordo.`,
    `Leyó en el cartel de ${random.pick(PLACES)}: «Prohibido amarrar después de las diez».`,
    `Dijo «no» tres veces y «sí» una sola, junto a ${random.pick(PLACES)}.`,
    `${random.pick(NAMES)} calló… y esperó.`,
    `—No sé… —admitió ${random.pick(NAMES)}.`,
    `Lo que había en ${random.pick(PLACES)}:\n\n- sal\n- velas\n- pan`,
    '---',
    '-----',
    `La primera línea de la frase,  \ncontinúa en la segunda (${n}).`,
    `Una frase que se parte aquí,\n  y sigue sangrada en la línea siguiente (${n}).`,
    `Volvió *despacio* a ${random.pick(PLACES)}, y **${random.pick(NAMES)}** no dijo nada.`,
  ];
  const variants = [];
  for (let k = 0; k < 3; k++) {
    const all = pool(k);
    const own = all.filter((_, i) => i % 3 === k);
    const extra = random.shuffle(all.filter((_, i) => i % 3 !== k)).slice(0, 3);
    variants.push(startWithProse(random.shuffle([...own, ...extra]).map((from) => ({ from }))).map((p) => p.from));
  }
  return variants;
}

test('norm-4 · variation: three seeded parts built from the rule\'s own cases (lists, "---", hard breaks, indented lines, emphasis, hyphenated words) say «en orden» and mark nothing', async () => {
  const variants = cleanVariants(20261209);
  const extra = variants.map((paragraphs, i) => [`${CHAPTER_5}/part-${i + 3}.md`, `${frontMatterOf(i + 3, ['Parte (III)', 'Parte (IV)', 'Parte (V)'][i])}${paragraphs.join('\n\n')}\n`]);
  await session({ extra }, async ({ browser }) => {
    await openPart2(browser);
    for (const [i] of variants.entries()) {
      const label = ['Parte (III)', 'Parte (IV)', 'Parte (V)'][i];
      await openBranch(browser, label);
      await sleep(500);
      await pressReview(browser);
      const { slips, words } = await waitForResult(browser);
      assert.equal(slips, 0, `${label} follows the norm, yet the panel says ${JSON.stringify(words)}`);
      assertNoMarks(await blocksOf(browser), `${label} follows the norm, yet it is marked`);
    }
  });
});

// ── norm-14: «Uno a uno» ────────────────────────────────────────────────────────────────────────────

const currentMark = (browser) => browser.execute(() => [...document.querySelectorAll('main .vv-norm-current')].map((mark) => mark.textContent));

test('norm-14 · «Uno a uno» goes through the misspellings and then the slips, and «Arreglar» fixes only the one it is on', async () => {
  await session({}, async ({ space, browser }) => {
    await opened(browser, space);
    await check(browser, 3);
    await pressInPanel(browser, 'Uno a uno');
    // The misspellings come first: she leaves each as it is, and the slips of the norm follow.
    const title = async () => (await panelWords(browser)).find((word) => / · \d+ de \d+$/.test(word)) ?? '';
    await eventually(title, (words) => words.startsWith('Ortografía · 1 de '), { message: 'the first misspelling' });
    for (let left = 0; left < 5 && (await title()).startsWith('Ortografía'); left++) await pressInPanel(browser, 'Dejar así');
    await waitForLine(browser, 'Rayas y comillas · 1 de 3', { message: 'the first of the three slips' });
    assert.deepEqual(await currentMark(browser), ['-Esta noche no subo al faro, Iris.'], 'the first slip, the first dialogue line, is marked apart from the others');
    assert.ok((await panelWords(browser)).includes('El diálogo se abre con raya, no con guion.'), 'the panel says why');
    const offersAll = async () => (await panelControls(browser)).some((control) => /^Arreglar los/.test(control.text));
    assert.equal(await offersAll(), false, 'while the author goes one by one the panel does not offer to fix them all');
    await pressInPanel(browser, 'Dejar así');
    await waitForLine(browser, 'Rayas y comillas · 1 de 2', { message: 'the next slip, without the one she left' });
    assert.deepEqual(await currentMark(browser), ['"el Faro"'], 'the second slip, in the order of the text: the straight quotes of "el Faro"');
    await pressInPanel(browser, 'Arreglar');
    const only = Buffer.from(fixAll(TEXT_2, [['"el Faro"', '«el Faro»']]), 'utf8');
    await waitForBytes(space, PART_2, only, 'part-2.md after fixing only the second slip: the other two stay as they were');
    await waitForLine(browser, 'Rayas y comillas · 1 de 1', { message: 'the last slip, still one by one' });
    assert.equal((await currentMark(browser)).length, 1, 'the last slip is marked');
    await browser.execute(() => document.activeElement?.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, composed: true })));
    await eventually(async () => (await panelControls(browser)).some((control) => control.text === 'Uno a uno'), Boolean, { message: 'Escape ends going one by one' });
    await waitForSlips(browser, 1, { message: 'the slip she left is no longer counted' });
    assert.deepEqual(await currentMark(browser), [], 'no slip is marked apart');
  });
});

// ── norm-5, norm-6, norm-7 (@property): the fix, one change the author can undo ─────────────────────

test('norm-5 · "Arreglar los 3" turns the two "-" lines into "—" lines and "el Faro" into «el Faro» and changes no other byte of part-2.md', async () => {
  await session({}, async ({ space, browser }) => {
    const { before } = await opened(browser, space);
    await check(browser, 3);
    await pressInPanel(browser, COPY.fix3);
    await waitForBytes(space, PART_2, FIXED_2, 'part-2.md after the fix: only the two dashes and the quotes differ');
    await waitForSlips(browser, 0);
    const shown = (await blocksOf(browser)).map((b) => b.text);
    assert.ok(shown.some((t) => t.startsWith('—Esta noche no subo al faro')), 'the editor shows the first dialogue line with "—"');
    assert.ok(shown.some((t) => t.startsWith('—¿Piensas quedarte callada')), 'the editor shows the second dialogue line with "—"');
    assert.ok(shown.some((t) => t.includes('decía «el Faro» en letras')), 'the editor shows the quotes as «el Faro»');
    assertNoMarks(await blocksOf(browser), 'after the fix nothing is marked');
    await sleep(2500); // a later save of the editor's text must not change the file either
    assertSameBytes(bytes(space, PART_2), FIXED_2, 'part-2.md two seconds after the fix');
    assert.equal(snapshotDiff(before, snapshot(space)), withLog(`changed ${PART_2}`), 'the fix changed something besides part-2.md and the decision log');
  });
});

test('norm-6 · Command-Z once brings back both "-" lines and the straight quotes at once, and after 2 seconds the panel counts them again and part-2.md holds its original bytes', async () => {
  await session({}, async ({ space, browser }) => {
    await opened(browser, space);
    await check(browser, 3);
    await pressInPanel(browser, COPY.fix3);
    await waitForBytes(space, PART_2, FIXED_2, 'part-2.md after the fix');
    await waitForSlips(browser, 0);
    // The fix button is gone; the editor must hold the focus so the author's Command-Z reaches its undo
    // handler, not whatever held the button.
    assert.ok((await page(browser, 'editor')).focused, 'after the fix the editor holds the focus, so Command-Z can undo the fix');

    const pressedAt = Date.now();
    // The keys and the reading in one turn of the page: what one Command-Z brings back is there with the press, long before
    // the pause that saves, however busy the Mac is.
    const now = await browser.execute(() => {
      const text = document.querySelector('main [contenteditable="true"]');
      text.focus();
      for (const type of ['keydown', 'keyup']) text.dispatchEvent(new KeyboardEvent(type, { key: 'z', code: 'KeyZ', metaKey: true, bubbles: true, cancelable: true }));
      return [...text.children].map((block) => block.textContent.replace(/\s+/g, ' ').trim());
    });
    assert.ok(now.some((t) => t.includes('"el Faro"')), `the editor shows the straight quotes with the press; it shows ${JSON.stringify(now)}`);
    assert.ok(now.some((t) => t.startsWith('-Esta noche no subo al faro')), 'one Command-Z brings back the first "-" line');
    assert.ok(now.some((t) => t.startsWith('- ¿Piensas quedarte callada')), 'one Command-Z brings back the second "-" line');
    assert.ok(!now.some((t) => t.includes('«el Faro»')), 'the editor still shows the fixed quotes');

    await waitForBytes(space, PART_2, ORIGINAL_2, 'part-2.md after the 2-second pause, which saves the undone text', Math.max(0, pressedAt + 5000 - Date.now()));
    await waitForSlips(browser, 3, { message: 'the panel counting the three slips again, by itself' });
    await sleep(1500);
    assertSameBytes(bytes(space, PART_2), ORIGINAL_2, 'part-2.md a little after it was saved back');
  });
});

test('norm-7 · fixing "--No lo sé...", "- ¿Vienes?" and "La campana  sonó." writes "—No lo sé…", "—¿Vienes?" and "La campana sonó." and keeps every other byte, the list, "---" and the line break included', async () => {
  await session({ part2: 'part-2-norm-3.md' }, async ({ space, browser }) => {
    const { before } = await opened(browser, space);
    await check(browser, 4);
    await pressInPanel(browser, 'Arreglar los 4');
    await waitForBytes(space, PART_2, FIXED_N3, 'the part of norm-3 after the fix');
    await waitForSlips(browser, 0);
    const shown = (await blocksOf(browser)).map((b) => b.text);
    assert.ok(shown.includes('—No lo sé…') && shown.includes('—¿Vienes?') && shown.includes('La campana sonó.'), `the editor shows the fixed lines; it shows ${JSON.stringify(shown)}`);
    await sleep(2500);
    assertSameBytes(bytes(space, PART_2), FIXED_N3, 'the part of norm-3 two seconds after the fix');
    assert.equal(snapshotDiff(before, snapshot(space)), withLog(`changed ${PART_2}`), 'the fix changed something besides the part and the decision log');
  });
});

/** Moves the first paragraph that is not a rule to the front: a "---" right after the front matter's own "---" would be taken for it. */
function startWithProse(paragraphs) {
  const first = paragraphs.findIndex((p) => !/^-+$/.test(p.from));
  return [paragraphs[first], ...paragraphs.filter((_, i) => i !== first)];
}

/** A part with one slip per paragraph, each in its own paragraph, and what each must become; plus things that are no slip. */
function slippedVariant(seed, kinds, order, label) {
  const random = seeded(seed);
  const word = () => random.pick(['marea', 'faro', 'ancla', 'niebla', 'cuerda', 'boya']);
  const name = () => random.pick(NAMES);
  const make = {
    dash0: () => {
      const from = `-Sube, ${name()}, que sube la ${word()}.`;
      return [from, from.replace(/^-/, '—')];
    },
    dash1: () => { const n = name(); const w = word(); return [`- Mira la ${w}, ${n}.`, `—Mira la ${w}, ${n}.`]; },
    dash2: () => { const n = name(); const w = word(); return [`--Cuidado con la ${w}, ${n}.`, `—Cuidado con la ${w}, ${n}.`]; },
    dash3: () => { const n = name(); const w = word(); return [`-- Dónde está la ${w}, ${n}.`, `—Dónde está la ${w}, ${n}.`]; },
    dash4: () => { const w = word(); return [`-   ¿Y la ${w}?`, `—¿Y la ${w}?`]; },
    dots: () => { const w = word(); return [`Y entonces... se oyó la ${w}.`, `Y entonces… se oyó la ${w}.`]; },
    quote: () => { const w = word(); return [`Leyó "la ${w}" en voz alta.`, `Leyó «la ${w}» en voz alta.`]; },
    space2: () => { const w = word(); return [`La  ${w} cambió de rumbo.`, `La ${w} cambió de rumbo.`]; },
    space3: () => { const w = word(); return [`El   ${w} subía despacio.`, `El ${w} subía despacio.`]; },
  };
  const slips = kinds.map((kind) => make[kind]());
  const decoys = random.shuffle([
    'Lo que había en el cesto:\n\n- sal\n- velas',
    '---',
    '—Esta línea ya sigue la norma —dijo Nora.',
    `Volvió *despacio*, y **${name()}** no dijo nada.`,
    'Una frase con salto,  \nque sigue en la línea siguiente.',
    'Otra frase que se parte,\n  y sigue sangrada.',
  ]).slice(0, 4);
  const order2 = startWithProse(random.shuffle([...slips.map(([from, to]) => ({ from, to })), ...decoys.map((d) => ({ from: d, to: d }))]));
  const head = frontMatterOf(order, label);
  return {
    count: slips.length,
    before: Buffer.from(`${head}${order2.map((p) => p.from).join('\n\n')}\n`, 'utf8'),
    after: Buffer.from(`${head}${order2.map((p) => p.to).join('\n\n')}\n`, 'utf8'),
  };
}

test('norm-7 · variation: seeded parts with a "-" or "--" with and without spaces after it, three dots, a doubled and a tripled space and a pair of quotes are fixed slip by slip and nothing else changes', async () => {
  const variants = [
    slippedVariant(20261209, ['dash0', 'dash3', 'dots', 'quote', 'space3', 'dash4'], 3, 'Parte (III)'),
    slippedVariant(20261210, ['dash1', 'dash2', 'dots', 'quote', 'space2'], 4, 'Parte (IV)'),
  ];
  const extra = variants.map((v, i) => [`${CHAPTER_5}/part-${i + 3}.md`, v.before]);
  await session({ extra }, async ({ space, browser }) => {
    await openPart2(browser);
    await sleep(2500);
    const before = snapshot(space);
    for (const [i, variant] of variants.entries()) {
      const label = ['Parte (III)', 'Parte (IV)'][i];
      const rel = `${CHAPTER_5}/part-${i + 3}.md`;
      await openBranch(browser, label);
      await sleep(500);
      await pressReview(browser);
      const { slips, words } = await waitForResult(browser);
      assert.equal(slips, variant.count, `${label} holds ${variant.count} slips; the panel says ${JSON.stringify(words)}`);
      await pressInPanel(browser, `Arreglar los ${variant.count}`);
      await waitForBytes(space, rel, variant.after, `${label} after the fix`);
      await waitForSlips(browser, 0);
      await sleep(2500);
      assertSameBytes(bytes(space, rel), variant.after, `${label} two seconds after the fix`);
    }
    assert.equal(snapshotDiff(before, snapshot(space)), withLog(...['part-3.md', 'part-4.md'].map((f) => `changed ${CHAPTER_5}/${f}`)), 'the fixes changed something besides the two parts and the decision log');
  });
});

// ── norm-8, norm-12, norm-13: a fix applies only to the text its check read ─────────────────────────

test('norm-8 · when another program adds "Nota al margen." to part-2.md, no fix ever loses it: the panel reads the new text and fixes over it', async () => {
  await session({}, async ({ space, browser }) => {
    await opened(browser, space);
    await check(browser, 3);
    // Pressed at the very moment the file changes, the fix is refused by the engine's revision guard or made over the new text
    // once the window has it; either way the other program's words stay.
    const note = '\nNota al margen.\n';
    appendFileSync(path.join(space, PART_2), note);
    await pressInPanel(browser, COPY.fix3).catch(() => undefined);
    await sleep(3000);
    assert.ok(bytes(space, PART_2).toString('utf8').endsWith(note), 'part-2.md keeps what the other program wrote');
    const left = Buffer.concat([ORIGINAL_2, Buffer.from(note, 'utf8')]);
    const fixed = Buffer.concat([FIXED_2, Buffer.from(note, 'utf8')]);
    if (bytes(space, PART_2).equals(left)) {
      await waitForSlips(browser, 3, { message: 'the panel counting the slips of the text the other program left' });
      await pressInPanel(browser, COPY.fix3);
    }
    await waitForBytes(space, PART_2, fixed, 'part-2.md with the three slips fixed and the other program\'s words');
    await waitForSlips(browser, 0);
    await sleep(2500);
    assertSameBytes(bytes(space, PART_2), fixed, 'part-2.md a little later');
  });
});

test('norm-12 · «Arreglar los 3» pressed right after typing "Sí" saves it first, fixes the three slips and keeps "Sí"', async () => {
  await session({}, async ({ space, browser }) => {
    await opened(browser, space);
    await check(browser, 3);
    await typeAtEnd(browser, -1, ' Sí', { gap: 30 });
    assert.ok(bytes(space, PART_2).equals(ORIGINAL_2), 'the typing is not saved yet');
    await pressInPanel(browser, COPY.fix3);
    const expected = Buffer.from(FIXED_2.toString('utf8').replace(/\n$/, ' Sí\n'), 'utf8');
    await waitForBytes(space, PART_2, expected, 'part-2.md with what was typed and the three slips fixed');
    await waitForSlips(browser, 0);
    const texts = (await blocksOf(browser)).map((b) => b.text);
    assert.ok(texts.at(-1).endsWith(' Sí'), `the editor ends its last paragraph with "Sí": ${JSON.stringify(texts.at(-1).slice(-40))}`);
    await sleep(2500);
    assertSameBytes(bytes(space, PART_2), expected, 'part-2.md a little later');
  });
});

test('norm-13 · opening part 1 closes the check of part 2, marks nothing in part 1 and changes no file', async () => {
  await session({}, async ({ space, browser }) => {
    await opened(browser, space);
    await check(browser, 3);
    await sleep(2500);
    const before = snapshot(space);
    await openBranch(browser, 'Parte (I)');
    await sleep(500);
    const words = await panelWords(browser);
    for (const copy of [COPY.heading, COPY.row, COPY.clear, COPY.fix3]) assert.ok(!words.includes(copy), `the check panel is still open after opening part 1: it shows "${copy}"`);
    await noFix(browser, 'after opening part 1');
    assertNoMarks(await blocksOf(browser), 'part 1 is marked');
    assert.equal(slipsOf(words), null, 'the panel still reports a check');
    await sleep(2500);
    assert.equal(snapshotDiff(before, snapshot(space)), '', 'opening part 1 changed a file of the space');
  });
});

// ── norm-11: typing not yet saved is saved, then checked ────────────────────────────────────────────

test('norm-11 · pressing «Revisar» less than 2 seconds after typing "Y luego..." saves it first, then counts 4 slips and marks the dots', async () => {
  await session({}, async ({ space, browser }) => {
    const { before } = await opened(browser, space);
    const lastKey = await typeAtEnd(browser, -1, TYPED_11, { gap: 30 });
    assert.ok(bytes(space, PART_2).equals(ORIGINAL_2), 'the typing was saved before the author pressed «Revisar»');
    await pressReview(browser);
    const pressedAfter = Date.now() - lastKey;
    assert.ok(pressedAfter < 1500, `«Revisar» was pressed ${pressedAfter} ms after the last key; the scenario needs it well before the 2-second pause`);

    // Read the file in the same round in which the panel is first seen saying the count.
    const seen = await eventually(
      async () => {
        const words = await panelWords(browser);
        return slipsOf(words) === 4 ? { words, file: bytes(space, PART_2), at: Date.now() - lastKey } : { words, file: null };
      },
      (s) => s.file !== null,
      { timeout: 15_000, interval: 25, message: 'the panel counting 4 slips' },
    );
    assert.ok(seen.file.toString('utf8').includes('Y luego...'), 'the panel said so while part-2.md did not yet hold "Y luego..."');
    assertMarks(await blocksOf(browser), [...MARKS_2, MARK_11], 'the three slips of part 2 and the dots just typed are marked');
    await sleep(3000);
    assertSameBytes(bytes(space, PART_2), EXPECTED_11, 'part-2.md holds the typed words and nothing else of its own');
    assert.equal(snapshotDiff(before, snapshot(space)), withLog(`changed ${PART_2}`), 'the check changed something besides part-2.md and the decision log');
  });
});
