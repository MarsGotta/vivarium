// Runs the CLI protocols against the real loopback MCP server, with no external service.
import assert from 'node:assert/strict';
import { appendFileSync, existsSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';

const file = (name) => new URL(name, import.meta.url);
const cli = path.basename(process.argv[1]);
const args = process.argv.slice(2);
// Both read what they are asked from stdin. Codex gets the fixed layer first, fenced, and the task after it.
const asksOnStdin = args.at(-1) === '-' || args[0] === '-p';
const said = asksOnStdin ? readFileSync(0, 'utf8') : '';
const prompt = cli === 'codex' ? said.split('\n--- END THE AUTHOR\'S MATERIAL ---\n\n').at(-1) : said;
const config = JSON.parse(readFileSync(file('consistency.json')));
const log = (event) => console.log(JSON.stringify(event));
const run = args.includes('exec') || args[0] === '-p';
const token = process.env.VIVARIUM_MCP_TOKEN;
assert.deepEqual(Object.keys(process.env).filter((key) => ![
  'HOME', 'USER', 'LANG', 'TMPDIR', 'PATH', '__CF_USER_TEXT_ENCODING', ...(run ? ['VIVARIUM_MCP_TOKEN'] : []), ...(args.includes('features') ? ['CODEX_HOME'] : []),
  ...(cli === 'claude' && run ? ['CLAUDE_CODE_DISABLE_AUTO_MEMORY'] : []),
].includes(key)), []);

const features = [
  ['shell_tool', 'stable', true], ['view_image', 'stable', true], ['memories', 'stable', true],
  ['image_generation', 'stable', true], ['computer_use', 'stable', true], ['browser_use', 'stable', true],
  ['in_app_browser', 'stable', true], ['code_mode_host', 'stable', true], ['goals', 'stable', true],
  ['sleep_tool', 'stable', true], ['hooks', 'stable', true], ['apps', 'stable', true],
  ['plugins', 'stable', true], ['multi_agent', 'deprecated', true], ['remote_plugin', 'stable', true],
  ['shell_snapshot', 'stable', true], ['mcp_connection_sharing', 'stable', true], ['sqlite', 'removed', true],
  ['agent_message_board', 'under development', false],
];

if (args[0] === 'features' && args[1] === 'list') {
  assert.ok(existsSync(process.env.CODEX_HOME));
  for (const [name, stage, enabled] of features) console.log(`${name.padEnd(40)} ${stage.padEnd(18)} ${enabled}`);
} else if (args.includes('status')) {
  const connected = config[cli] === 'connected';
  if (cli === 'codex' && config.codex === 'apiKey') {
    console.error('API key configured - sk-…fixture');
    process.exit(0);
  }
  if (config[cli] === 'error') process.exit(2);
  if (cli === 'codex') console.error(connected ? 'Logged in using ChatGPT' : 'Not logged in');
  else log({ loggedIn: connected, authMethod: connected ? 'claude.ai' : 'none' });
  process.exitCode = Number(!connected);
} else if (args.includes('login')) {
  writeFileSync(file('login'), '');
  if (config.failure === 'hold-login') await untilReleased();
  config[cli] = 'connected';
  writeFileSync(file('consistency.json'), JSON.stringify(config));
} else if (args.includes('--version')) {
  console.log(cli === 'codex' ? 'codex-cli 0.174.0' : '2.1.337 (Claude Code)');
} else {
  assert.ok(run);
  assert.match(token, /^[\w-]+$/);
  assert.ok(args.every((arg) => !arg.includes(token)));
  await check();
}

function endpoint() {
  const option = (name) => args[args.indexOf(name) + 1];
  if (cli === 'claude') {
    assert.equal(option('--tools'), '');
    assert.ok(args.includes('--strict-mcp-config'));
    return JSON.parse(option('--mcp-config')).mcpServers.vivarium.url;
  }
  for (const key of ['sandbox_mode="read-only"', 'default_permissions="vivarium"']) assert.ok(args.includes(key), `codex exec without ${key}`);
  const disabled = args.flatMap((arg, at) => (arg === '--disable' ? [args[at + 1]] : []));
  assert.deepEqual(disabled.sort(), features.filter(([name, stage, on]) => on && stage !== 'removed' && !['mcp_connection_sharing', 'code_mode_host'].includes(name))
    .map(([name]) => name).concat(features.some(([name]) => name === 'hooks') ? [] : ['hooks']).sort(),
  'memories and hooks are off whatever the listing holds');
  for (const key of ['memories.generate_memories=false', 'memories.use_memories=false', 'skills.bundled.enabled=false']) assert.ok(args.includes(key), key);
  for (const flag of ['--ignore-user-config', '--ignore-rules', '--skip-git-repo-check', '--ephemeral', '--json',
    'approval_policy="never"', 'web_search="disabled"', 'forced_login_method=chatgpt', 'project_doc_max_bytes=0']) {
    assert.ok(args.includes(flag), flag);
  }
  assert.ok(args.every((arg, at) => arg !== '-c' || args[at + 1] !== undefined));
  assert.ok(!process.cwd().includes('tidewater'));
  const server = args.find((item) => item.startsWith('mcp_servers='));
  assert.ok(server.includes('required=true') && server.includes('bearer_token_env_var="VIVARIUM_MCP_TOKEN"'));
  return server.match(/url="([^"]+)"/)[1];
}

async function check() {
  const url = endpoint();
  writeFileSync(file(`${cli}-run`), '');
  const mcp = await connect(url);
  if (cli === 'claude') log({ type: 'system', subtype: 'init', mcp_servers: [{ name: 'vivarium', status: 'connected' }] });
  const tools = await mcp('tools/list');
  assert.deepEqual(tools.tools.map(({ name }) => name).sort(),
    ['begin_lens', 'list_branches', 'list_roots', 'list_scenes', 'list_skills', 'propose_comment', 'query_graph', 'read_branch', 'read_canon', 'read_character_functions', 'read_comments', 'read_craft_metrics',
      'read_decisions', 'read_discoveries', 'read_knowledge', 'read_marks', 'read_memory', 'read_more', 'read_notebook', 'read_preferences', 'read_root', 'read_scene', 'read_scene_checks', 'read_setups', 'read_skill', 'read_story_state', 'read_style', 'read_task_context', 'read_timeline', 'read_tree', 'read_voice', 'read_where_we_are', 'read_work_document', 'search_canon', 'search_conversations', 'search_memory', 'search_work']);
  if (config.failure === 'hold' || (config.hold && cli === 'claude')) await untilReleased();
  const branch = prompt.match(/branch id "([^"]+)"/)[1];
  let uses = 0;
  // Claude reports each tool call in its stream, as the real CLI does; a tool the engine has no stage for cuts the run.
  const call = async (name, arguments_ = {}, { refused = false } = {}) => {
    const id = `toolu_${++uses}`;
    if (cli === 'claude') log({ type: 'assistant', message: { content: [{ type: 'tool_use', id, name: `mcp__vivarium__${name}`, input: arguments_ }] } });
    const reply = await mcp('tools/call', { name, arguments: arguments_ });
    if (cli === 'claude') log({ type: 'user', message: { content: [{ type: 'tool_result', tool_use_id: id, is_error: reply.isError === true }] } });
    assert.equal(reply.isError === true, refused, reply.content[0].text);
    return reply.content[0].text;
  };
  // Every reading but the one against the facts: it goes through its lenses and leaves one comment in the first.
  const lenses = prompt.match(/Review these lenses in order: ([a-z, ]+)\./)?.[1].split(', ') ?? [];
  if (!lenses.includes('continuity')) {
    writeFileSync(file(`${cli}-${lenses.join('-')}`), prompt);
    if (config.failure === `hold-${lenses[0]}`) await untilReleased();
    await call('read_branch', { branch });
    for (const lens of lenses) {
      await call('begin_lens', { lens });
      if (lens === 'norm') await call('propose_comment', { branch, quote: 'culpa suya', label: 'norma', rationale: 'Mejor una coma antes de «que era».' });
      const found = { branch, quote: 'era culpa suya', label: 'oficio', rationale: 'El imperfecto se repite en el párrafo.', proposal: 'fue culpa suya' };
      // Carrying on after Claude's limit, the same quote is proposed again: the engine decides what to do with it.
      if (lens === 'craft' && cli === 'codex' && config.failure === `limit-${lenses[0]}`) await mcp('tools/call', { name: 'propose_comment', arguments: found });
      else if (lens === 'craft') await call('propose_comment', found);
      if (cli === 'claude' && config.failure === `limit-${lenses[0]}`) {
        log({ type: 'rate_limit_event', rate_limit_info: { status: 'rejected', resetsAt: 1796922000 } });
        log({ type: 'result', subtype: 'success', is_error: true });
        process.exitCode = 1;
        return;
      }
    }
    if (cli === 'codex') log({ type: 'turn.completed', usage: { input_tokens: 1, output_tokens: 1 } });
    else log({ type: 'result', subtype: 'success', is_error: false });
    return;
  }
  // The check asks the engine who knows what, instead of comparing the roots' lines itself.
  assert.match(prompt, /read_story_state/);
  assert.match(prompt, /read_knowledge with this branch/);
  assert.match(prompt, /read_timeline/);
  assert.match(prompt, /search_canon/);
  // ...and what the scenes' times and the roots' lines already warn about, so it proposes only the indirect cases (scene-ledger-7).
  assert.match(prompt, /read_scene_checks with this branch/);
  assert.match(prompt, /read_knowledge with a scene id/);
  const state = JSON.parse(await call('read_story_state'));
  const knowledge = JSON.parse(await call('read_knowledge', { branch }));
  const timeline = JSON.parse(await call('read_timeline'));
  const sceneChecks = JSON.parse(await call('read_scene_checks', { branch }));
  const sceneKnowledge = JSON.parse(await call('read_knowledge', { branch, index: 0 }));
  writeFileSync(file(`${cli}-story`), JSON.stringify({ state, knowledge, timeline, sceneChecks, sceneKnowledge }));
  assert.ok((await call('read_branch', { branch })).includes(config.text));
  const root = await call('read_root', { root: config.root });
  writeFileSync(file(`${cli}-root`), root);
  assert.ok(root.includes(config.told ?? config.evidence));
  const { branches } = JSON.parse(await call('list_branches'));
  assert.ok(branches.some(({ id, status }) => id === config.published && status === 'stable'));
  assert.match(await call('read_branch', { branch: config.published }), /Iris dejó el farol/);
  if (config.type === 'Secret') {
    const checked = branches.findIndex(({ id }) => id === branch);
    const later = branches.findIndex(({ id }) => id.endsWith('/part-3.md'));
    assert.ok(later > checked);
  }
  await call('query_graph');
  // The author's skills are read when they fit; a skill that is not there is refused and the check goes on.
  await call('list_skills');
  await call('read_skill', { name: 'no-existe' }, { refused: true });
  await call('begin_lens', { lens: 'continuity' });
  for (let again = config.failure === 'duplicate' ? 2 : 1; again > 0; again--) {
    await call('propose_comment', { branch, quote: config.quote, label: 'continuidad', root: config.root, rationale: config.rationale });
  }
  if (cli === 'codex' && config.failure === 'write') {
    appendFileSync(config.part, '\nChanged by fake Codex\n');
    return untilReleased();
  }
  if (cli === 'codex' && ['codex', 'expired'].includes(config.failure)) {
    const message = config.failure === 'expired' ? '401 Unauthorized' : 'Unavailable';
    log({ type: 'turn.failed', error: { message } });
    process.exitCode = 1;
    return;
  }
  if (cli === 'codex') log({ type: 'turn.completed', usage: { input_tokens: 1, output_tokens: 1 } });
  else log({ type: 'result', subtype: 'success', is_error: false });
}

async function untilReleased() {
  const deadline = Date.now() + 30_000;
  while (!existsSync(file('release')) && Date.now() < deadline) await delay(50);
  assert.ok(existsSync(file('release')), 'the test did not release the CLI');
}

async function connect(url) {
  const headers = { accept: 'application/json, text/event-stream', 'content-type': 'application/json', authorization: `Bearer ${token}` };
  const post = (body) => fetch(url, { method: 'POST', headers, body: JSON.stringify({ jsonrpc: '2.0', ...body }), signal: AbortSignal.timeout(5000) });
  const reply = async (response) => {
    assert.equal(response.status, 200);
    const body = await response.text();
    const data = body.split(/\r?\n/).find((line) => /^data:\s*\{/.test(line));
    return JSON.parse(data ? data.slice(5) : body).result;
  };
  const response = await post({ id: 1, method: 'initialize', params: {
    protocolVersion: '2025-11-25', capabilities: {}, clientInfo: { name: 'fake-consistency', version: '1' },
  } });
  headers['mcp-protocol-version'] = (await reply(response)).protocolVersion;
  const sessionId = response.headers.get('mcp-session-id');
  if (sessionId) headers['mcp-session-id'] = sessionId;
  assert.equal((await post({ method: 'notifications/initialized' })).status, 202);
  let id = 1;
  return async (method, params) => reply(await post({ id: ++id, method, params }));
}
