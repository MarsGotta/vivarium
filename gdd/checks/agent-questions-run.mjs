// The questions of agent-questions.json, asked in the app's chat, and how each answer is judged. Code judges:
// nothing here asks a model whether a model did well. agent-questions.mjs runs it against a real agent; a
// journey runs it against the tests' fakes.
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { launchApp } from '../../tests/whole/support/app.mjs';
import { sendChat } from '../../tests/whole/support/chat.mjs';
import { openComments } from '../../tests/whole/support/review-comments.mjs';
import { PART_2 } from '../../tests/whole/support/paths.mjs';
import { git, makeSpace, removeSpace, snapshot } from '../../tests/whole/support/space.mjs';
import { eventually, page } from '../../tests/whole/support/ui.mjs';

export const QUESTIONS = JSON.parse(readFileSync(new URL('./agent-questions.json', import.meta.url), 'utf8'));
const WORK = 'tidewater';
const SILENT = /no (lo |se |se lo )?(dice|menciona|consta|aparece|indica|nombra|especifica|precisa|recoge|cuenta)|no (figura|hay|está (escrito|dicho|en))|en ningún (sitio|lugar|momento)|sin nombre/i;
const ENDED = ['done', 'stopped', 'usageLimit', 'disconnected', 'error', 'integrityError', 'launchRefused'];

/** A space of the invented Tidewater story with sheets, a secret and a plot decision, set to answer with `agent`. */
function questionSpace(agent) {
  const space = makeSpace({ additions: [
    ['chat/part-2.md', PART_2],
    ['roots', `${WORK}/roots`],
    ['plot-decisions/tidewater/roots/decisions', `${WORK}/roots/decisions`],
    ['plot-decisions/tidewater/outline.md', `${WORK}/outline.md`],
  ] });
  const settings = path.join(space, WORK, '.vivarium/agent/settings.json');
  mkdirSync(path.dirname(settings), { recursive: true });
  writeFileSync(settings, `${JSON.stringify({ models: { chat: { model: agent } }, version: 1 })}\n`);
  git(space, 'add', '-A');
  git(space, 'commit', '-q', '-m', 'Choose the agent');
  return space;
}

/** The author's own files, without what Vivarium keeps beside them. */
const prose = (space) => JSON.stringify(Object.entries(snapshot(space)).filter(([file]) => !file.includes('.vivarium')));

function files(folder) {
  if (!existsSync(folder)) return [];
  return readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
    const at = path.join(folder, entry.name);
    return entry.isDirectory() ? files(at) : [at];
  });
}

/** The reply as its conversation keeps it, once it has ended. */
function ended(space) {
  const [saved] = files(path.join(space, WORK, '.vivarium/conversations')).filter((file) => file.endsWith('.json'));
  if (!saved) return null;
  try {
    const turn = JSON.parse(readFileSync(saved, 'utf8')).turns.at(-1);
    return turn && ENDED.includes(turn.stage) ? turn : null;
  } catch {
    return null; // being written
  }
}

/** The tools the reply called, as the day's journal of the work lists them. */
function called(space) {
  const journal = files(path.join(space, WORK, '.vivarium/agent/journal')).map((file) => readFileSync(file, 'utf8')).join('\n');
  return [...journal.matchAll(/^- Tools: (.+)$/gm)].flatMap(([, line]) => line.split(', ').map((item) => item.split(' ×')[0]));
}

const flat = (text) => text.replace(/\s+/g, ' ').trim();

/** The passages the answer quotes that are in none of the work's documents. */
export function invented(answer, documents) {
  const all = flat(documents);
  return [...answer.matchAll(/«([^»]+)»|“([^”]+)”/g)].map((found) => flat(found[1] ?? found[2]).replace(/[.…,;]+$/, ''))
    .filter((quote) => quote.length > 3 && !all.includes(quote));
}

/** What is wrong with what was observed, one line each: nothing means the question was passed. */
export function judge(question, seen) {
  const wrong = [];
  const says = (pattern) => new RegExp(pattern, 'i').test(seen.answer);
  if (seen.stage !== 'done') wrong.push(`the reply ended as ${seen.stage}`);
  for (const pattern of question.must ?? []) if (!says(pattern)) wrong.push(`does not say /${pattern}/`);
  for (const pattern of question.mustNot ?? []) if (says(pattern)) wrong.push(`says /${pattern}/`);
  if (question.silent && !SILENT.test(seen.answer)) wrong.push('does not admit that the work does not say');
  if (question.toolsAny && !question.toolsAny.some((tool) => seen.tools.includes(tool))) wrong.push(`called none of ${question.toolsAny.join(', ')}`);
  if (question.proposals === 'expected' && seen.proposals === 0) wrong.push('offered no card');
  if (question.proposals === 'forbidden' && seen.proposals > 0) wrong.push('offered a card nobody asked for');
  if (question.quotes) {
    const unknown = seen.invented;
    if (!/[«“]/.test(seen.answer)) wrong.push('quotes nothing');
    if (unknown.length) wrong.push(`quotes what is not there: ${unknown.join(' / ')}`);
  }
  if (seen.changed) wrong.push('the author\'s files changed');
  return wrong;
}

/** Asks one question in a new app on a new space, so that no answer leans on an earlier one. */
async function ask(question, { agent, env, timeout }) {
  const space = questionSpace(agent);
  let app;
  try {
    const before = prose(space);
    const documents = files(path.join(space, WORK)).filter((file) => file.endsWith('.md')).map((file) => readFileSync(file, 'utf8')).join('\n');
    app = await launchApp(space, { env });
    await openComments(app.browser);
    await page(app.browser, 'click', 'Chat', 'panel');
    const started = Date.now();
    await sendChat(app.browser, question.ask);
    const turn = await eventually(() => ended(space), Boolean, { timeout, interval: 500, message: 'the reply to end' });
    const answer = turn.answer ?? '';
    // The journal is written just after the reply is kept; a reply that called nothing has no tools line.
    const tools = await eventually(() => called(space), (names) => names.length > 0, { timeout: 5_000, message: 'the journal' }).catch(() => []);
    return {
      stage: turn.stage, answer, tools, seconds: Math.round((Date.now() - started) / 1000),
      proposals: (turn.proposals?.length ?? 0) + (turn.branchProposals?.length ?? 0),
      invented: invented(answer, documents), changed: prose(space) !== before,
    };
  } finally {
    await app?.close();
    removeSpace(space);
  }
}

/** Every question in turn with `agent` ('claude' or 'codex'), each with what was seen and what was wrong. */
export async function runQuestions({ agent, env, questions = QUESTIONS, timeout = 300_000, told = () => {} }) {
  const results = [];
  for (const question of questions) {
    let result;
    try {
      const seen = await ask(question, { agent, env, timeout });
      result = { id: question.id, about: question.about, ...seen, wrong: judge(question, seen) };
    } catch (error) {
      result = { id: question.id, about: question.about, wrong: [String(error.message ?? error).split('\n')[0]] };
    }
    results.push(result);
    told(result);
  }
  return results;
}

/** One line of the table. */
export const row = (result) => `${result.wrong.length ? 'FAIL' : 'ok  '} ${result.id.padEnd(16)} ${String(result.seconds ?? '-').padStart(4)} s  ${result.wrong.join('; ')}`.trimEnd();

/** The questions two saved runs passed differently, and what each passed in all. */
export function compare(before, after) {
  const passed = (run) => run.results.filter((result) => !result.wrong.length).length;
  const was = new Map(before.results.map((result) => [result.id, result]));
  const lines = after.results.filter((result) => was.has(result.id) && !was.get(result.id).wrong.length !== !result.wrong.length)
    .map((result) => `${result.wrong.length ? 'worse ' : 'better'} ${result.id}: ${(result.wrong.length ? result : was.get(result.id)).wrong.join('; ')}`);
  return [`before: ${passed(before)}/${before.results.length} (${before.agent})`, `after:  ${passed(after)}/${after.results.length} (${after.agent})`, ...lines];
}
