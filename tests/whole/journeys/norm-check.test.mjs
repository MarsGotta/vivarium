// gdd:norm-1, norm-2, norm-3, norm-4 (@property), norm-5, norm-6, norm-7 (@property), norm-8, norm-10,
// norm-11, norm-12, norm-13, norm-14 — "Comprobar" finds the norm slips of a part without any AI and "Arreglar" fixes
// them in one change the author can undo, only on the text the check read.
// (norm-9, the look of the check panel, is judged by tests/whole/design/norm-check-panel.test.mjs.)
//
// The part is the one the author sees: the app is started on a prepared space whose part 2 is a fixture
// of fixtures/norm-check, the author presses the title bar's "Comprobar", and everything is read where the
// scenario says it appears: the check panel's lines, the underlines drawn in the editor's text, and the
// bytes of the files of the space. The expected bytes after a fix are written here, slip by slip, from
// the fixture's own text; nothing in this file reads the product's rules.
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
  pressComprobar,
  pressInPanel,
  pressUndo,
  replaceOnce,
  resultLineOf,
  waitForLine,
  waitForResult,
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
  { block: 'Esta noche no subo al faro', ctx: '-Esta', required: [[0, 1]], allowed: [0, 5] },
  // A dialogue line opening with "- " is a block the editor shows read-only (the engine classifies it as a list item);
  // only its opening dash is a slip, so the underline may cover the dash and its space, never the dialogue that follows.
  { block: '¿Piensas quedarte callada', ctx: '- ¿Piensas', required: [[0, 2]], allowed: [0, 2] },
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
const LINE_N3 = 'Norma: 2 guiones en vez de raya, 1 puntos suspensivos, 1 espacio doble';
const MARKS_N3 = [
  { block: 'No lo sé', ctx: '--No', required: [[0, 2]], allowed: [0, 4] },
  { block: 'No lo sé', ctx: 'sé...', required: [[2, 5]], allowed: [0, 5] },
  { block: '¿Vienes?', ctx: '- ¿Vienes?', required: [[0, 2]], allowed: [0, 2] },
  { block: 'campana', ctx: 'campana  sonó', required: [[7, 9]], allowed: [0, 13] },
];

const LINE_11 = 'Norma: 2 guiones en vez de raya, 1 comillas rectas, 1 puntos suspensivos';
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

/** Presses "Comprobar" and waits for the panel to say `line`. */
async function check(browser, line) {
  await pressComprobar(browser);
  return waitForLine(browser, line);
}

const noFix = async (browser, message) => assert.equal(await offersFix(browser), false, `${message}: the panel offers ${JSON.stringify((await panelControls(browser)).map((c) => c.text))}`);

// ── norm-1, norm-2, norm-10: the three slips of part 2, with no AI and with a silent one ───────────

test('norm-1 · "Comprobar" on part 2 says "Norma: 2 guiones en vez de raya, 1 comillas rectas", marks the three slips and leaves every file of the space as it was, the decision log aside', async () => {
  await session({}, async ({ space, browser }) => {
    const { before, commits } = await opened(browser, space);
    const status = await page(browser, 'shownText', 'statusBar');
    assert.ok(status.includes('Sin IA'), `no AI is connected: the status bar should say so, it says "${status}"`);

    await check(browser, COPY.three);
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
    await check(browser, COPY.three);
    await sleep(2500);
    assert.deepEqual(fakes.starts(), [], 'the check started a program called claude or codex');
    assert.deepEqual(await watcher.stop(), [], 'the app has a child process that looks like an agent');
  });
});

test('norm-10 · with a signed-in Claude Code that answers nothing the panel still says "Norma: 2 guiones en vez de raya, 1 comillas rectas", with the same marks', async () => {
  await session({ agents: { signedIn: true } }, async ({ browser, fakes, watcher }) => {
    await openPart2(browser);
    await sleep(500);
    await check(browser, COPY.three);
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
    await check(browser, LINE_N3);
    const blocks = await blocksOf(browser);
    assert.ok(blocks.some((b) => b.text.includes('velas')), 'the editor shows the list "- sal", "- velas"');
    assertMarks(blocks, MARKS_N3, 'the four slips are marked, and nothing else (neither "- sal" nor "- velas")');
  });
});

// ── norm-4 (@property): text that follows the norm raises no warning ────────────────────────────────

test('norm-4 · a part with "—" dialogue, incisos, "franco-alemán", «» quotes and "…" says «Norma · en orden» and marks nothing', async () => {
  await session({ part2: 'part-2-clean.md' }, async ({ browser }) => {
    await openPart2(browser);
    await sleep(500);
    await pressComprobar(browser);
    const { line, words } = await waitForResult(browser);
    assert.equal(line, COPY.clean, `the panel says ${JSON.stringify(words)}`);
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

test('norm-4 · variation: three seeded parts built from the rule\'s own cases (lists, "---", hard breaks, indented lines, emphasis, hyphenated words) say «Norma · en orden» and mark nothing', async () => {
  const variants = cleanVariants(20261209);
  const extra = variants.map((paragraphs, i) => [`${CHAPTER_5}/part-${i + 3}.md`, `${frontMatterOf(i + 3, ['Parte (III)', 'Parte (IV)', 'Parte (V)'][i])}${paragraphs.join('\n\n')}\n`]);
  await session({ extra }, async ({ browser }) => {
    await openPart2(browser);
    for (const [i] of variants.entries()) {
      const label = ['Parte (III)', 'Parte (IV)', 'Parte (V)'][i];
      await openBranch(browser, label);
      await sleep(500);
      await pressComprobar(browser);
      const { line, words } = await waitForResult(browser);
      assert.equal(line, COPY.clean, `${label} follows the norm, yet the panel says ${JSON.stringify(words)}`);
      assertNoMarks(await blocksOf(browser), `${label} follows the norm, yet it is marked`);
    }
  });
});

// ── norm-14: «Uno a uno» ────────────────────────────────────────────────────────────────────────────

const currentMark = (browser) => browser.execute(() => [...document.querySelectorAll('main .vv-norm-current')].map((mark) => mark.textContent));

test('norm-14 · "Uno a uno" marks one slip at a time and "Arreglar esta" fixes only that one', async () => {
  await session({}, async ({ space, browser }) => {
    await opened(browser, space);
    await check(browser, COPY.three);
    await pressInPanel(browser, 'Uno a uno');
    await waitForLine(browser, 'Aviso 1 de 3', { message: 'the first of the three slips' });
    assert.deepEqual(await currentMark(browser), ['-'], 'the first slip, the "-" of the first dialogue line, is marked apart from the others');
    const offersAll = async () => (await panelControls(browser)).some((control) => /^Arreglar los/.test(control.text));
    assert.equal(await offersAll(), false, 'while the author goes one by one the panel does not offer to fix them all');
    await pressInPanel(browser, 'Siguiente');
    await waitForLine(browser, 'Aviso 2 de 3', { message: 'the second slip' });
    assert.deepEqual(await currentMark(browser), ['"el Faro"'], 'the second slip, in the order of the text: the straight quotes of "el Faro"');
    await pressInPanel(browser, 'Arreglar esta');
    const only = Buffer.from(fixAll(TEXT_2, [['"el Faro"', '«el Faro»']]), 'utf8');
    await waitForBytes(space, PART_2, only, 'part-2.md after fixing only the second slip: the other two stay as they were');
    await waitForLine(browser, 'Aviso 2 de 2', { message: 'the next slip, still one by one' });
    assert.ok((await panelWords(browser)).includes('Norma: 2 guiones en vez de raya'), 'the panel counts the two slips left');
    assert.equal((await currentMark(browser)).length, 1, 'the next slip is marked');
    await pressInPanel(browser, 'Listo');
    await eventually(offersAll, Boolean, { message: 'the fix of the rest offered again' });
    assert.ok((await panelControls(browser)).some((control) => control.text === 'Arreglar los 2'), 'after «Listo» the panel offers to fix the two left at once again');
    assert.deepEqual(await currentMark(browser), [], 'no slip is marked apart');
  });
});

// ── norm-5, norm-6, norm-7 (@property): the fix, one change the author can undo ─────────────────────

test('norm-5 · "Arreglar los 3" turns the two "-" lines into "—" lines and "el Faro" into «el Faro» and changes no other byte of part-2.md', async () => {
  await session({}, async ({ space, browser }) => {
    const { before } = await opened(browser, space);
    await check(browser, COPY.three);
    await pressInPanel(browser, COPY.fix3);
    await waitForBytes(space, PART_2, FIXED_2, 'part-2.md after the fix: only the two dashes and the quotes differ');
    await waitForLine(browser, COPY.clean);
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

test('norm-6 · Command-Z once brings back both "-" lines and the straight quotes at once, asks for a new check, and after 2 seconds part-2.md holds its original bytes', async () => {
  await session({}, async ({ space, browser }) => {
    await opened(browser, space);
    await check(browser, COPY.three);
    await pressInPanel(browser, COPY.fix3);
    await waitForBytes(space, PART_2, FIXED_2, 'part-2.md after the fix');
    await waitForLine(browser, COPY.clean);
    // The fix button is gone; the editor must hold the focus so the author's Command-Z reaches its undo
    // handler, not whatever held the button.
    assert.ok((await page(browser, 'editor')).focused, 'after the fix the editor holds the focus, so Command-Z can undo the fix');

    await pressUndo(browser);
    const pressedAt = Date.now();
    const at = async () => ({ blocks: (await blocksOf(browser)).map((b) => b.text), words: await panelWords(browser) });
    const now = await eventually(at, ({ blocks, words }) => blocks.some((t) => t.includes('"el Faro"')) && words.includes(COPY.stale), {
      timeout: 1000,
      interval: 40,
      message: 'the editor showing the straight quotes and the panel asking for a new check, right after Command-Z (before the pause that saves)',
    });
    assert.ok(now.blocks.some((t) => t.startsWith('-Esta noche no subo al faro')), 'one Command-Z brings back the first "-" line');
    assert.ok(now.blocks.some((t) => t.startsWith('- ¿Piensas quedarte callada')), 'one Command-Z brings back the second "-" line');
    assert.ok(!now.blocks.some((t) => t.includes('«el Faro»')), 'the editor still shows the fixed quotes');
    assertNoMarks(await blocksOf(browser), 'right after Command-Z a slip is marked');
    await noFix(browser, 'right after Command-Z');
    assert.ok(!now.words.includes(COPY.clean) && !now.words.includes(COPY.three), `the panel still reports a result: ${JSON.stringify(now.words)}`);

    await waitForBytes(space, PART_2, ORIGINAL_2, 'part-2.md after the 2-second pause, which saves the undone text', Math.max(0, pressedAt + 5000 - Date.now()));
    await sleep(1500);
    assertSameBytes(bytes(space, PART_2), ORIGINAL_2, 'part-2.md a little after it was saved back');
  });
});

test('norm-7 · fixing "--No lo sé...", "- ¿Vienes?" and "La campana  sonó." writes "—No lo sé…", "—¿Vienes?" and "La campana sonó." and keeps every other byte, the list, "---" and the line break included', async () => {
  await session({ part2: 'part-2-norm-3.md' }, async ({ space, browser }) => {
    const { before } = await opened(browser, space);
    await check(browser, LINE_N3);
    await pressInPanel(browser, 'Arreglar los 4');
    await waitForBytes(space, PART_2, FIXED_N3, 'the part of norm-3 after the fix');
    await waitForLine(browser, COPY.clean);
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
      await pressComprobar(browser);
      const { line, words } = await waitForResult(browser);
      assert.ok(line && line.startsWith('Norma: '), `${label} holds ${variant.count} slips; the panel says ${JSON.stringify(words)}`);
      await pressInPanel(browser, `Arreglar los ${variant.count}`);
      await waitForBytes(space, rel, variant.after, `${label} after the fix`);
      await waitForLine(browser, COPY.clean);
      await sleep(2500);
      assertSameBytes(bytes(space, rel), variant.after, `${label} two seconds after the fix`);
    }
    assert.equal(snapshotDiff(before, snapshot(space)), withLog(...['part-3.md', 'part-4.md'].map((f) => `changed ${CHAPTER_5}/${f}`)), 'the fixes changed something besides the two parts and the decision log');
  });
});

// ── norm-8, norm-12, norm-13: a fix applies only to the text its check read ─────────────────────────

test('norm-8 · after another program adds "Nota al margen." to part-2.md, "Arreglar los 3" writes nothing, part-2.md keeps the other program\'s bytes and the panel asks for a new check', async () => {
  await session({}, async ({ space, browser }) => {
    await opened(browser, space);
    await check(browser, COPY.three);
    // The author presses "Arreglar" while it is still offered, so it is the engine's stale-revision
    // guard that refuses the fix over the other program's bytes — not the watcher taking the button
    // away first. The watcher may win that race; when it does, check again and press once more, until
    // a press lands while the fix is offered. Swallowing the press would let a build with no guard pass.
    let note = '';
    let pressed = false;
    for (let attempt = 0; attempt < 5 && !pressed; attempt++) {
      if (attempt > 0) await check(browser, COPY.three);
      note += '\nNota al margen.\n';
      appendFileSync(path.join(space, PART_2), '\nNota al margen.\n');
      pressed = await pressInPanel(browser, COPY.fix3).then(() => true, () => false);
    }
    assert.ok(pressed, 'the author never pressed "Arreglar los 3" while it was offered, so the engine\'s stale-revision guard was never exercised');
    const theirs = Buffer.concat([ORIGINAL_2, Buffer.from(note, 'utf8')]);
    await waitForLine(browser, COPY.stale, { timeout: 8000, message: 'the check panel asking for a new check after the other program changed part 2' });
    await noFix(browser, 'after the other program changed part 2');
    assertSameBytes(bytes(space, PART_2), theirs, 'part-2.md holds exactly the bytes the other program left');
    await sleep(3000); // a save of the old text or a late fix would have landed by now
    assertSameBytes(bytes(space, PART_2), theirs, 'part-2.md three seconds later');
    await noFix(browser, 'three seconds later');
  });
});

test('norm-12 · typing "Sí" after the check takes "Arreglar los 3" and the marks away at once, and the editor keeps the three slips as they were', async () => {
  await session({}, async ({ space, browser }) => {
    await opened(browser, space);
    await check(browser, COPY.three);
    const typedAt = await typeAtEnd(browser, -1, ' Sí', { gap: 30 });
    const now = await eventually(async () => ({ words: await panelWords(browser), controls: await panelControls(browser) }), ({ words, controls }) => words.includes(COPY.stale) && !controls.some((c) => /^Arreglar/.test(c.text)), {
      timeout: 1500,
      interval: 40,
      message: 'the check panel asking for a new check and offering no fix, before the pause that saves the typing',
    });
    assert.ok(Date.now() - typedAt < 2000, 'the panel took 2 seconds or more to notice the typing');
    assert.ok(bytes(space, PART_2).equals(ORIGINAL_2), 'the panel only noticed once the typing was saved; the author had a fix on offer over text the check never read');
    assert.ok(!now.words.includes(COPY.three), 'the panel still shows the old result');
    const blocks = await blocksOf(browser);
    assertNoMarks(blocks, 'after typing a slip is still marked');
    const texts = blocks.map((b) => b.text);
    assert.ok(texts.at(-1).endsWith(' Sí'), `the editor ends its last paragraph with "Sí": ${JSON.stringify(texts.at(-1).slice(-40))}`);
    assert.ok(texts.some((t) => t.startsWith('-Esta noche')) && texts.some((t) => t.startsWith('- ¿Piensas')) && texts.some((t) => t.includes('"el Faro"')), 'the editor shows the three slips as they were');
  });
});

test('norm-13 · opening part 1 closes the check of part 2, marks nothing in part 1 and changes no file', async () => {
  await session({}, async ({ space, browser }) => {
    await opened(browser, space);
    await check(browser, COPY.three);
    await sleep(2500);
    const before = snapshot(space);
    await openBranch(browser, 'Parte (I)');
    await sleep(500);
    const words = await panelWords(browser);
    for (const copy of [COPY.heading, COPY.three, COPY.stale, COPY.clean, COPY.fix3]) assert.ok(!words.includes(copy), `the check panel is still open after opening part 1: it shows "${copy}"`);
    await noFix(browser, 'after opening part 1');
    assertNoMarks(await blocksOf(browser), 'part 1 is marked');
    assert.equal(resultLineOf(words), null, 'the panel still reports a check');
    await sleep(2500);
    assert.equal(snapshotDiff(before, snapshot(space)), '', 'opening part 1 changed a file of the space');
  });
});

// ── norm-11: typing not yet saved is saved, then checked ────────────────────────────────────────────

test('norm-11 · pressing "Comprobar" less than 2 seconds after typing "Y luego..." saves it first, then says "Norma: 2 guiones en vez de raya, 1 comillas rectas, 1 puntos suspensivos" and marks the dots', async () => {
  await session({}, async ({ space, browser }) => {
    const { before } = await opened(browser, space);
    const lastKey = await typeAtEnd(browser, -1, TYPED_11, { gap: 30 });
    assert.ok(bytes(space, PART_2).equals(ORIGINAL_2), 'the typing was saved before the author pressed "Comprobar"');
    await pressComprobar(browser);
    const pressedAfter = Date.now() - lastKey;
    assert.ok(pressedAfter < 1500, `"Comprobar" was pressed ${pressedAfter} ms after the last key; the scenario needs it well before the 2-second pause`);

    // Read the file in the same round in which the panel is first seen saying the count.
    const seen = await eventually(
      async () => {
        const words = await panelWords(browser);
        return words.includes(LINE_11) ? { words, file: bytes(space, PART_2), at: Date.now() - lastKey } : { words, file: null };
      },
      (s) => s.file !== null,
      { timeout: 15_000, interval: 25, message: `the check panel saying "${LINE_11}"` },
    );
    assert.ok(seen.file.toString('utf8').includes('Y luego...'), 'the panel said so while part-2.md did not yet hold "Y luego..."');
    assertMarks(await blocksOf(browser), [...MARKS_2, MARK_11], 'the three slips of part 2 and the dots just typed are marked');
    await sleep(3000);
    assertSameBytes(bytes(space, PART_2), EXPECTED_11, 'part-2.md holds the typed words and nothing else of its own');
    assert.equal(snapshotDiff(before, snapshot(space)), withLog(`changed ${PART_2}`), 'the check changed something besides part-2.md and the decision log');
  });
});
