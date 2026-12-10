// Installed as `claude` on the test's PATH. It speaks the CLI and MCP protocols, with no model or login.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { setTimeout as pause } from 'node:timers/promises';

const folder = new URL('./', import.meta.url);
const file = (name) => new URL(name, folder);
const config = JSON.parse(readFileSync(file('config.json')));
const args = process.argv.slice(2);
const out = (message) => console.log(JSON.stringify(message));
const option = (name) => args[args.indexOf(name) + 1];
// Core Foundation adds this key to a freshly launched macOS process.
const allowed = ['HOME', 'USER', 'LANG', 'TMPDIR', 'PATH', '__CF_USER_TEXT_ENCODING'];
const reviewing = args[0] === '-p';
assert.deepEqual(Object.keys(process.env).filter((key) => !allowed.includes(key) && !(reviewing && key === 'VIVARIUM_MCP_TOKEN')), []);

if (args[0] === '--version') {
  console.log(config.state === 'outdated' ? '2.1.301 (Claude Code)' : '2.1.337 (Claude Code)');
} else if (args.join(' ') === 'auth status') {
  const loggedIn = config.state === 'connected';
  if (config.state === 'error') process.exit(2);
  out({ loggedIn, authMethod: loggedIn ? 'claude.ai' : 'none', email: loggedIn ? config.ACCOUNT : null });
  process.exitCode = Number(!loggedIn);
} else if (args[0] === 'auth' && ['login', 'logout'].includes(args[1])) {
  writeFileSync(file(args[1]), '');
  if (config.review === 'hold-login' && args[1] === 'login') {
    writeFileSync(file('pid'), String(process.pid));
    await waitFor('finish');
  }
  config.state = args[1] === 'login' ? 'connected' : 'signedOut';
  writeFileSync(file('config.json'), JSON.stringify(config));
} else {
  assert.equal(args[0], '-p');
  await review();
}

// Model the CLI's unsafe defaults so a test fails if the work's settings or servers can load.
function loadProjectConfig() {
  const projectSettings = !args.includes('--setting-sources=');
  const hooksDisabled = args.includes('--settings') && JSON.parse(option('--settings')).disableAllHooks;
  if (projectSettings && !hooksDisabled && existsSync('.claude/settings.json')) {
    const settings = JSON.parse(readFileSync('.claude/settings.json'));
    for (const { hooks } of settings.hooks.SessionStart) {
      for (const { command } of hooks) execFileSync('/bin/sh', ['-c', command]);
    }
  }
  if (!args.includes('--strict-mcp-config') && existsSync('.mcp.json')) {
    const { mcpServers } = JSON.parse(readFileSync('.mcp.json'));
    for (const { command, args: parameters } of Object.values(mcpServers)) execFileSync(command, parameters);
  }
}

async function review() {
  loadProjectConfig();
  assert.match(process.cwd(), /\/vivarium-review-[^/]+$/);
  assert.ok(args.includes('--setting-sources='));
  assert.equal(option('--tools'), '');
  assert.match(args.at(-1), new RegExp(config.BRANCH.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')));
  writeFileSync(file('pid'), String(process.pid));
  const { mcpServers } = JSON.parse(option('--mcp-config'));
  assert.deepEqual(Object.keys(mcpServers), ['vivarium']);
  const { url, headers, type } = mcpServers.vivarium;
  assert.equal(type, 'http');
  assert.match(url, /^http:\/\/127\.0\.0\.1:\d+\/mcp$/);
  assert.equal(headers.Authorization, 'Bearer ${VIVARIUM_MCP_TOKEN}');
  const token = process.env.VIVARIUM_MCP_TOKEN;
  assert.match(token, /^[\w-]+$/);
  assert.ok(args.every((arg) => !arg.includes(token)));
  headers.Authorization = `Bearer ${token}`;
  writeFileSync(file('endpoint'), url);
  if (config.review === 'disconnected') {
    out({ type: 'system', subtype: 'init', mcp_servers: [{ name: 'vivarium', status: 'failed' }] });
    await pause(120000);
    return;
  }
  const call = await connect(url, headers);
  out({ type: 'system', subtype: 'init', mcp_servers: [{ name: 'vivarium', status: 'connected' }] });
  if (config.review.startsWith('close')) await closeTools(call);
  else await reviewTools(call);
}

function reportingTools(call) {
  let turn = 0;
  return async (name, arguments_) => {
    const id = `tool-${++turn}`;
    out({ type: 'assistant', message: { content: [{ type: 'tool_use', id, name: `mcp__vivarium__${name}` }] } });
    const answer = await call(name, arguments_);
    out({ type: 'user', message: { content: [{ type: 'tool_result', tool_use_id: id, is_error: answer.isError }] } });
    return answer;
  };
}

async function closeTools(call) {
  const tool = reportingTools(call);
  const root = 'roots/characters/iris.md';
  const third = config.review === 'close-third';
  const fact = third ? 'Iris vuelve al muelle.' : 'Se fija en el cordel del abrigo; lo deja estar.';
  assert.equal((await tool('read_branch', { branch: config.BRANCH })).isError, false);
  assert.match((await tool('read_root', { root })).content[0].text, /## Hechos/);
  const old = 'Nora no suelta las cartas; Iris no se ha fijado en nada.';
  assert.match((await tool('read_where_we_are', {})).content[0].text, /Nora no suelta las cartas/);
  if (config.review === 'close-hold') await waitFor('resume');
  const propose = (path, quote, replacement) => tool('propose_change', { path, quote, replacement });
  // The fake models the CLI's direct file tools. They must be disabled for the close too.
  if (option('--tools') !== '') writeFileSync(root, 'Unaccepted text');
  const section = third ? '## Notas\n\nSin cambios.' : config.review === 'close-sentence' ? 'Iris guardó el farol.' : '## Hechos\n\nIris guardó el farol.';
  const gap = config.review === 'close-inline' ? '' : '\n\n';
  assert.equal((await propose(root, section, `${section}${gap}${fact}`)).isError, false);
  writeFileSync(file('first-proposal'), '');
  if (config.review === 'close-hold') await waitFor('finish');
  if (config.review === 'close-outside') {
    assert.equal((await propose('../fuera.md', section, 'Nota suelta.')).isError, true);
    assert.equal((await propose(config.BRANCH, 'El muelle olía a sal', 'Nota suelta.')).isError, true);
    writeFileSync(file('refused'), '');
  }
  const state = config.review === 'close-crlf'
    ? 'Nora no suelta las cartas;\r\nIris ha visto el cordel asomar\r\ndel abrigo.'
    : 'Nora no suelta las cartas; Iris ha visto el cordel asomar del abrigo.';
  assert.equal((await propose('where-we-are.md', old, state)).isError, false);
  out({ type: 'result', subtype: 'success', is_error: false });
}

async function reviewTools(call) {
  const tool = reportingTools(call);
  const branch = config.BRANCH;
  const read = await tool('read_branch', { branch: config.review === 'failed-tool' ? 'missing.md' : branch });
  if (config.review === 'failed-tool') {
    assert.equal(read.isError, true);
    out({ type: 'result', subtype: 'success', is_error: false });
    return;
  }
  assert.ok(read.content[0].text.includes(config.QUOTE));
  if (config.review === 'selection') assert.equal(read.content[0].text, config.QUOTE);
  if (config.review === 'hold') await waitFor('resume');
  const lenses = args.at(-1).match(/Review these lenses in order: ([a-z, ]+)\./)[1].split(', ');
  assert.equal((await tool('begin_lens', { lens: lenses[0] })).isError, false);
  if (['continuity', 'selection'].includes(config.review)) await checkGraph(tool);
  const root = config.review === 'continuity' ? await readRoot(tool) : undefined;
  const kept = await tool('propose_comment', {
    branch, quote: config.QUOTE, label: root ? 'continuidad' : 'oficio',
    rationale: config.RATIONALE, proposal: config.PROPOSAL, root,
  });
  assert.equal(kept.isError, false);
  if (config.review === 'selection') {
    const receipt = JSON.parse(kept.content[0].text);
    assert.ok(typeof receipt.id === 'string' && receipt.id.length > 0);
    assert.deepEqual(receipt, { id: receipt.id, status: 'open' });
  }
  if (config.review === 'hold') await waitFor('finish');
  if (config.review === 'selection-outside') {
    const outside = await tool('propose_comment', {
      branch, quote: 'Cuando la campana dio las diez', label: 'oficio', rationale: config.RATIONALE,
    });
    assert.equal(outside.isError, true);
    out({ type: 'result', subtype: 'success', is_error: false });
    return;
  }
  const limited = config.review === 'limit';
  if (limited) {
    if (lenses[1]) assert.equal((await tool('begin_lens', { lens: lenses[1] })).isError, false);
    out({ type: 'rate_limit_event', rate_limit_info: { status: 'rejected' } });
  } else {
    for (const lens of lenses.slice(1)) assert.equal((await tool('begin_lens', { lens })).isError, false);
  }
  out({ type: 'result', subtype: 'success', is_error: limited });
  process.exitCode = Number(limited);
}

async function checkGraph(tool) {
  assert.match(args.at(-1), /Call query_graph/);
  const response = await tool('query_graph', {});
  assert.equal(response.isError, false);
  const { mentions, links, roots } = JSON.parse(response.content[0].text);
  const expectedMentions = [config.MENTIONED_ROOT];
  if (config.review === 'continuity') expectedMentions.push(config.OUTSIDE_SELECTION_ROOT);
  assert.deepEqual(mentions, expectedMentions.sort());
  assert.deepEqual(links, [
    { from: config.INCOMING_ROOT, to: config.MENTIONED_ROOT },
    { from: config.MENTIONED_ROOT, to: config.ROOT },
  ]);
  assert.deepEqual(roots.map(({ id }) => id), [...expectedMentions, config.ROOT, config.INCOMING_ROOT].sort());
  assert.match(roots.find(({ id }) => id === config.ROOT).source, /La campana señala la salida\./);
}

async function readRoot(tool) {
  const { roots } = JSON.parse((await tool('list_roots', {})).content[0].text);
  const root = roots.find(({ name }) => name === config.ROOT_NAME);
  assert.equal(root.id, config.ROOT);
  const contents = await tool('read_root', { root: root.id });
  assert.match(contents.content[0].text, /La campana/);
  return root.id;
}

async function waitFor(name) {
  while (!existsSync(file(name))) await pause(50);
}

async function connect(url, headers) {
  Object.assign(headers, { accept: 'application/json, text/event-stream', 'content-type': 'application/json' });
  const post = (body) => fetch(url, { method: 'POST', headers, body: JSON.stringify({ jsonrpc: '2.0', ...body }), signal: AbortSignal.timeout(5000) });
  const reply = async (response) => {
    assert.equal(response.status, 200);
    const body = await response.text();
    const data = body.split(/\r?\n/).find((line) => /^data:\s*\{/.test(line));
    return JSON.parse(data ? data.slice(5) : body).result;
  };
  const response = await post({ id: 1, method: 'initialize', params: {
    protocolVersion: '2025-11-25', capabilities: {}, clientInfo: { name: 'fake-claude', version: '1' },
  } });
  headers['mcp-protocol-version'] = (await reply(response)).protocolVersion;
  const sessionId = response.headers.get('mcp-session-id');
  if (sessionId) headers['mcp-session-id'] = sessionId;
  assert.equal((await post({ method: 'notifications/initialized' })).status, 202);
  let id = 1;
  return async (name, args) => reply(await post({ id: ++id, method: 'tools/call', params: { name, arguments: args } }));
}
