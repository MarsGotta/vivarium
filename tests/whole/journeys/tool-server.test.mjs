// gdd:tools-1, tools-2, tools-3, tools-4, tools-5, tools-6, tools-7
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { appendFileSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:net';
import path from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { launchApp } from '../support/app.mjs';
import { INDEX } from '../support/mentions.mjs';
import { PART_2 } from '../support/paths.mjs';
import { TEXT, writeWhereWeAre } from '../support/resume.mjs';
import { bytes, git, makeSpace, removeSpace, snapshot, splitBranch, text } from '../support/space.mjs';
import { closeWork, eventually, expandAll, openBranch, openWork, page } from '../support/ui.mjs';

const FORMER_DISCOVERY = '.vivarium/mcp.json';
const BRANCH = PART_2.slice('tidewater/'.length);
const LEAVES = `tidewater/.vivarium/leaves/${BRANCH}.json`;
const ANCHORS = `tidewater/.vivarium/comment-anchors/${BRANCH}.json`;
const QUOTE = 'Cuando la campana dio las diez';
const RATIONALE = 'En la parte (I) solo Nora conoce la señal.';
const PROPOSAL = 'Cuando sonó la campana';
const ROOT = 'roots/objects/campana.md';
// tools-5: four reads, read_story_state among them, and one comment.
const TOOLS = ['list_branches', 'read_branch', 'read_where_we_are', 'read_story_state', 'propose_comment', 'read_more'];

function post(url, message, headers = {}) {
  return fetch(url, {
    method: 'POST',
    headers: { accept: 'application/json, text/event-stream', 'content-type': 'application/json', ...headers },
    body: JSON.stringify({ jsonrpc: '2.0', ...message }),
    // Only a guard against a hung server: eight clients at once, on a machine running several apps, can take seconds.
    signal: AbortSignal.timeout(30_000),
  });
}

async function reply(response) {
  assert.equal(response.status, 200);
  const body = await response.text();
  if (response.headers.get('content-type')?.includes('text/event-stream')) {
    const data = body.split(/\r?\n/)
      .filter((line) => line.startsWith('data:'))
      .map((line) => line.slice('data:'.length).trim())
      .find(Boolean);
    assert.ok(data, 'the MCP stream contains a JSON-RPC response after any empty priming event');
    return JSON.parse(data);
  }
  return JSON.parse(body);
}

async function connect({ url, token }) {
  const headers = { authorization: `Bearer ${token}` };
  const initial = await post(url, {
    id: 1,
    method: 'initialize',
    params: { protocolVersion: '2025-11-25', capabilities: {}, clientInfo: { name: 'vivarium-journey', version: '1' } },
  }, headers);
  const initialized = await reply(initial);
  headers['mcp-protocol-version'] = initialized.result.protocolVersion;
  const sessionId = initial.headers.get('mcp-session-id');
  if (sessionId) headers['mcp-session-id'] = sessionId;
  const notice = await post(url, { method: 'notifications/initialized' }, headers);
  assert.equal(notice.status, 202);
  let nextId = 2;
  return async (method, params) => {
    const message = await reply(await post(url, { id: nextId++, method, params }, headers));
    assert.equal(message.error, undefined);
    return message.result;
  };
}

function authorFiles(space) {
  return Object.fromEntries(Object.entries(snapshot(space)).filter(([, value]) => value !== 'folder'));
}

async function fakeAgent() {
  const runs = [];
  const server = createServer((connection) => {
    const chunks = [];
    connection.on('data', (chunk) => chunks.push(chunk));
    connection.on('end', () => runs.push(JSON.parse(Buffer.concat(chunks).toString())));
  });
  await new Promise((resolve, reject) => {
    server.once('error', reject);
    server.listen(0, '127.0.0.1', resolve);
  });
  server.unref();
  return {
    env: {
      VIVARIUM_DEBUG_MCP_AGENT: fileURLToPath(new URL('../support/mcp-agent.mjs', import.meta.url)),
      VIVARIUM_DEBUG_MCP_AGENT_PORT: String(server.address().port),
    },
    count: () => runs.length,
    next: () => eventually(() => runs.shift(), Boolean, { message: 'configuration delivered to the fake agent' }),
    close: () => server.close(),
  };
}

function listeners(pid) {
  return execFileSync('lsof', ['-nP', '-a', '-p', String(pid), '-iTCP', '-sTCP:LISTEN', '-Fn'], { encoding: 'utf8' })
    .split('\n').filter((line) => line.startsWith('n')).map((line) => line.slice(1));
}

function assertNoCredential(dir, token) {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const file = path.join(dir, entry.name);
    if (entry.isDirectory()) assertNoCredential(file, token);
    else if (entry.isFile()) {
      // WebKit can remove its own transient files while the app runs.
      let contents;
      try {
        contents = readFileSync(file);
      } catch (error) {
        if (error.code !== 'ENOENT') throw error;
      }
      assert.equal(contents?.includes(token) ?? false, false, `run credential in ${file}`);
    }
  }
}

async function showPart(browser) {
  await openWork(browser);
  await expandAll(browser);
  await openBranch(browser, 'Parte (II)');
  await page(browser, 'click', 'Comentarios', 'panel');
}

async function visibleComment(browser) {
  return eventually(() => browser.execute(() => {
    const card = document.querySelector('vv-panel vv-comment-card');
    return card?.getClientRects().length ? card.textContent : '';
  }), (card) => card?.includes(RATIONALE), { message: 'the proposed comment card in the workspace' });
}

test('tools-1 to tools-5 and tools-7 · the open work serves its prose and shows an agent comment without changing the manuscript', async () => {
  const space = makeSpace();
  appendFileSync(path.join(space, PART_2), `\n${QUOTE}, Iris se volvió por fin.\n\nEl faro seguía apagado.\n`);
  const root = path.join(space, 'tidewater', ROOT);
  mkdirSync(path.dirname(root), { recursive: true });
  writeFileSync(root, '---\ntype: Object\ntitle: La campana\n---\n\nLa campana señala la salida.\n');
  writeWhereWeAre(space, TEXT);
  mkdirSync(path.join(space, '.vivarium'));
  writeFileSync(path.join(space, FORMER_DISCOVERY), 'An author-owned file at the former discovery path.\n');
  git(space, 'add', '-A');
  git(space, 'commit', '-qm', 'Prepare work and branch context');
  const before = authorFiles(space);
  const agent = await fakeAgent();
  let app;
  try {
    app = await launchApp(space, { env: agent.env });
    const { browser } = app;
    const libraryListeners = listeners(app.pid);
    assert.equal(libraryListeners.length, 1, 'tools-7: only WebDriver listens in the library');
    assert.equal(agent.count(), 0);
    assert.deepEqual(authorFiles(space), before);

    await showPart(browser);
    const run = await agent.next();
    assert.equal(run.url, `http://127.0.0.1:${run.port}/mcp`);
    assert.deepEqual(listeners(app.pid).filter((address) => !libraryListeners.includes(address)), [`127.0.0.1:${run.port}`]);
    assertNoCredential(space, run.token);
    // The launcher gives the app a fresh home, including its macOS application data and caches.
    assertNoCredential(app.home, run.token);
    // mentions-6: opening the work can rebuild the SQLite cache before any tool runs.
    const opened = authorFiles(space);
    const { [INDEX]: cache, ...authored } = opened;
    assert.ok(cache);
    assert.deepEqual(authored, before);
    const list = { id: 1, method: 'tools/list' };
    assert.equal((await post(run.url, list)).status, 401);
    const wrongToken = run.token.slice(0, -1) + (run.token.endsWith('a') ? 'b' : 'a');
    assert.equal((await post(run.url, list, { authorization: `Bearer ${wrongToken}` })).status, 401);

    const mcp = await connect(run);
    assert.deepEqual((await mcp('tools/list')).tools.map(({ name }) => name), TOOLS);
    const call = (name, args = {}) => mcp('tools/call', { name, arguments: args });
    const prose = splitBranch(bytes(space, PART_2)).body;
    const location = splitBranch(bytes(space, 'tidewater/where-we-are.md')).body;
    assert.equal((await call('read_branch', { branch: BRANCH })).content[0].text, prose);
    assert.equal((await call('read_where_we_are')).content[0].text, location);
    const { branches } = JSON.parse((await call('list_branches')).content[0].text);
    const listed = branches.find(({ id }) => id === BRANCH);
    assert.equal(listed.level, 'part');
    assert.equal(listed.status, 'draft');

    const propose = (branch, quote, extra = {}) => call('propose_comment', { branch, quote, label: 'oficio', rationale: RATIONALE, ...extra });
    for (const [branch, quote] of [[BRANCH, 'Una frase que no está'], ['/tmp/outside.md', QUOTE], ['branches/../index.md', QUOTE]]) {
      const refused = await propose(branch, quote);
      assert.equal(refused.isError, true);
      assert.ok(refused.content[0].text);
    }
    assert.deepEqual(authorFiles(space), opened);

    const result = await propose(BRANCH, QUOTE, { label: 'continuidad', proposal: PROPOSAL, root: ROOT });
    assert.equal(result.isError, false);
    const leaves = JSON.parse(text(space, LEAVES));
    assert.equal(leaves.version, 1);
    assert.equal(leaves.comments.length, 1);
    const [kept] = leaves.comments;
    assert.deepEqual(JSON.parse(result.content[0].text), { id: kept.id, status: 'open' });
    assert.equal(kept.root, ROOT);
    assert.equal(kept.status, 'open');
    assert.equal(kept.author, 'ai');
    assert.ok(prose.includes(kept.prefix + kept.quote + kept.suffix));
    const card = await visibleComment(browser);
    // Since 24 December 2026 a continuity comment is named after its reading, «Historia».
    for (const words of ['Historia', QUOTE, PROPOSAL, RATIONALE]) assert.ok(card.includes(words));

    await closeWork(browser);
    // The server stops as the work closes; the library can be on screen a moment before the port is released.
    await eventually(() => listeners(app.pid), (now) => JSON.stringify(now) === JSON.stringify(libraryListeners), { message: 'only WebDriver listening once the work is closed' });
    await assert.rejects(post(run.url, list), TypeError);
    await showPart(browser);
    await visibleComment(browser);
    const reopened = await agent.next();
    assert.ok(reopened.token !== run.token, 'reopening uses a fresh token');
    assertNoCredential(space, reopened.token);
    assertNoCredential(app.home, reopened.token);
    await app.close();
    app = undefined;

    await assert.rejects(post(reopened.url, list), TypeError);
    const after = authorFiles(space);
    assert.ok(after[LEAVES]);
    assert.equal(git(space, 'show', `HEAD:${LEAVES}`), text(space, LEAVES));
    assert.equal(git(space, 'show', `HEAD:${FORMER_DISCOVERY}`), text(space, FORMER_DISCOVERY));
    delete after[LEAVES];
    delete after[ANCHORS];
    assert.deepEqual(after, opened);
  } finally {
    await app?.close();
    agent.close();
    removeSpace(space);
  }
});

test('tools-6 · eight simultaneous proposals are all kept without changing the branch', async () => {
  const space = makeSpace();
  const quotes = [
    'El muelle olía a sal',
    'Iris caminaba delante',
    'las manos hundidas en el chaquetón',
    'No hace falta que te quedes',
    'Me quedo.',
    'solo se oyó el agua contra los pilotes',
    'alguien silbaba una canción',
    'una tristeza que no era suya',
  ];
  const before = bytes(space, PART_2);
  const agent = await fakeAgent();
  let app;
  try {
    app = await launchApp(space, { env: agent.env });
    await openWork(app.browser);
    const run = await agent.next();
    const clients = await Promise.all(quotes.map(() => connect(run)));
    const results = await Promise.all(clients.map((mcp, index) => mcp('tools/call', {
      name: 'propose_comment',
      arguments: { branch: BRANCH, quote: quotes[index], label: 'oficio', rationale: RATIONALE },
    })));
    for (const answer of results) assert.equal(answer.isError, false);
    const { comments } = JSON.parse(text(space, LEAVES));
    assert.deepEqual(comments.map(({ quote }) => quote).sort(), quotes.sort());
    assert.equal(new Set(comments.map(({ id }) => id)).size, quotes.length);
    assert.deepEqual(bytes(space, PART_2), before);
  } finally {
    await app?.close();
    agent.close();
    removeSpace(space);
  }
});
