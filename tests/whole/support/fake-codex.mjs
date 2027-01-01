// Installed as `codex` on the test's PATH, beside the fake Claude. It speaks the CLI's status and run
// protocols and calls no model: a run records the prompt it was given, reads the branch and begins each
// lens through Vivarium's tools as a review does, and completes.
import assert from 'node:assert/strict';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { createInterface } from 'node:readline';

const file = (name) => new URL(name, import.meta.url);
const args = process.argv.slice(2);
// No test lasts this long: one still here was left alone, and nobody will tell it to go on.
setTimeout(() => process.exit(1), 600_000).unref();
const PACK_TASKS = { draft: 'write', chat: 'chat', review: 'review' };
const state = existsSync(file('codex.json')) ? JSON.parse(readFileSync(file('codex.json'))).state : 'connected';
const config = existsSync(file('codex.json')) ? JSON.parse(readFileSync(file('codex.json'))) : {};
const proposals = config.proposals ?? [];
const features = [
  ['shell_tool', 'stable', true], ['view_image', 'stable', true], ['memories', 'stable', true],
  ['mcp_connection_sharing', 'stable', true], ['code_mode_host', 'stable', true], ['sqlite', 'removed', true],
];

if (args[0] === 'app-server') {
  await appServer();
} else if (args[0] === 'features' && args[1] === 'list') {
  for (const [name, stage, enabled] of features) console.log(`${name.padEnd(40)} ${stage.padEnd(18)} ${enabled}`);
} else if (args.includes('status')) {
  console.error(state === 'connected' ? 'Logged in using ChatGPT' : 'Not logged in');
  process.exitCode = state === 'connected' ? 0 : 1;
} else if (args.includes('--version')) {
  console.log('codex-cli 0.174.0');
} else {
  // The prompt is read from stdin (`-`): nothing of the author's is on the command line. The fixed layer
  // comes before the task, as background in a fenced section.
  assert.equal(args.at(-1), '-', 'the prompt is read from stdin');
  const given = readFileSync(0, 'utf8');
  const fence = given.match(/^Background[^\n]*\n--- BEGIN THE AUTHOR'S MATERIAL ---\n([^]*?)\n--- END THE AUTHOR'S MATERIAL ---\n\n/);
  const prompt = fence ? given.slice(fence[0].length) : given;
  assert.ok(args.every((item) => !item.includes('Where you are') && !item.includes('These pages are put together')), 'nothing of hers on argv');
  // Like the real CLI, a run is read-only and reaches only the MCP server it was given.
  for (const flag of ['sandbox_mode="read-only"', 'default_permissions="vivarium"', '--ephemeral', '--ignore-user-config']) if (!args.includes(flag)) throw new Error(`codex exec without ${flag}`);
  // Whatever the listing says, memories and hooks are off, and the defensive keys are set.
  const disabled = args.flatMap((item, at) => (item === '--disable' ? [args[at + 1]] : []));
  for (const feature of ['memories', 'hooks', 'shell_tool']) if (!disabled.includes(feature)) throw new Error(`codex exec without --disable ${feature}`);
  // The real CLI has no tool without this host, and refuses one that proposes when it has nobody to ask.
  assert.ok(!disabled.includes('code_mode_host'), 'the host its tools are called from stays on');
  assert.ok(args.some((item) => item.startsWith('mcp_servers=') && item.includes('default_tools_approval_mode="approve"')), 'its tools are allowed');
  for (const key of ['memories.generate_memories=false', 'memories.use_memories=false', 'skills.bundled.enabled=false']) if (!args.includes(key)) throw new Error(`codex exec without ${key}`);
  writeFileSync(file('codex-run'), prompt);
  writeFileSync(file('codex-args'), JSON.stringify(args));
  // The stable part of a chat turn's context goes in as developer instructions, a TOML string; nothing else carries it.
  const instructions = fence?.[1];
  if (instructions) writeFileSync(file('codex-instructions'), instructions);
  assert.ok(!args.some((item) => item.startsWith('developer_instructions=')), 'no developer instructions on argv');
  const event = (value) => console.log(JSON.stringify(value));
  event({ type: 'thread.started', thread_id: 'fake-thread' });
  const chatting = prompt.includes('editorial conversation partner');
  // A chat turn, a draft and a review carry the fixed layer; the presence check, the run that learns from her
  // corrections and the bring-in are tasks of their own and carry none.
  const bringing = prompt.startsWith('Bring the author\'s existing folder');
  const bare = prompt.startsWith('Check who is present') || prompt.includes('Call read_rejections') || bringing;
  if (!bare && !instructions) throw new Error('a run without its fixed layer');
  if (bare && instructions) throw new Error('a small task carries no fixed layer');
  const drafting = prompt.startsWith('Draft a short passage');
  const checking = prompt.startsWith('Check who is present');
  // Only the presence check asks for low reasoning effort; the model stays the one the author configured.
  // A test that sets models in the author's settings says so with `tuned`, and reads the arguments itself.
  if (!config.tuned && args.includes('model_reasoning_effort="low"') !== checking) throw new Error('low effort belongs to the presence check only');
  if (!config.tuned && args.some((item) => item === '-m' || item === '--model' || item.startsWith('model='))) throw new Error('the configured model stays');
  if (config.run === 'limit') {
    event({ type: 'error', message: "You've hit your usage limit. Try again later." });
    event({ type: 'turn.failed', error: { message: "You've hit your usage limit." } });
    process.exitCode = 1;
  } else if (config.run === 'expired') {
    event({ type: 'error', message: '401 Unauthorized' });
    event({ type: 'turn.failed', error: { message: '401 Unauthorized' } });
    process.exitCode = 1;
  } else {
    if (checking) await presence();
    else if (chatting) await chat(prompt);
    else if (drafting) await draft(prompt);
    else if (bringing || prompt.startsWith('Close the editorial cycle')) await told();
    else await review(prompt);
    event({ type: 'turn.completed', usage: { input_tokens: 1, output_tokens: 1 } });
  }
}

/** «Which models do you have»: `initialize`, then `model/list`, and no thread. A test says which in `models`;
 * without it this is a version that answers nothing. */
async function appServer() {
  if (!config.models) return;
  for await (const line of createInterface({ input: process.stdin })) {
    const { id, method } = JSON.parse(line);
    assert.ok(['initialize', 'initialized', 'model/list'].includes(method), method);
    if (method === 'initialize') console.log(JSON.stringify({ id, result: {} }));
    if (method === 'model/list') console.log(JSON.stringify({ id, result: { data: config.models, nextCursor: null } }));
  }
}

/** A chat turn: Codex reads the active branch, as the chat prompt asks, and answers. */
async function chat(prompt) {
  const url = args.find((item) => item.startsWith('mcp_servers=')).match(/url="([^"]+)"/)[1];
  const call = await connect(url, process.env.VIVARIUM_MCP_TOKEN);
  const branch = prompt.match(/branch id "([^"]+)"/)[1];
  await call('tools/list');
  await readStory(call, 'chat', branch);
  await call('tools/call', { name: 'read_branch', arguments: { branch } });
  console.log(JSON.stringify({ type: 'item.completed', item: { id: 'item_0', type: 'agent_message', text: config.answer ?? 'Codex ve la campana en la salida.' } }));
}

/** The presence check: Codex reads the scenes it was asked about and proposes what the test says, each with its quote. */
async function presence() {
  const url = args.find((item) => item.startsWith('mcp_servers=')).match(/url="([^"]+)"/)[1];
  const call = await connect(url, process.env.VIVARIUM_MCP_TOKEN);
  const listed = await call('tools/list');
  writeFileSync(file('codex-presence-tools'), JSON.stringify(listed.tools.map(({ name }) => name)));
  const results = [];
  for (const proposal of config.presence ?? []) {
    await call('tools/call', { name: 'read_scene', arguments: { branch: proposal.branch, index: proposal.scene } });
    const reply = await call('tools/call', { name: 'propose_presence', arguments: proposal });
    results.push(reply?.isError === true);
  }
  writeFileSync(file('codex-presence'), JSON.stringify(results));
}

/** A close or a bring-in: Codex calls the tools the test says, in order, and every one is taken. */
async function told() {
  const url = args.find((item) => item.startsWith('mcp_servers=')).match(/url="([^"]+)"/)[1];
  const call = await connect(url, process.env.VIVARIUM_MCP_TOKEN);
  await call('tools/list');
  for (const [name, given] of config.calls ?? []) {
    const reply = await call('tools/call', { name, arguments: given });
    assert.equal(reply.isError === true, false, `${name}: ${reply.content?.[0]?.text}`);
  }
}

/** A draft: Codex submits it through the draft tool only, like Claude's draft agent. */
async function draft(prompt) {
  const url = args.find((item) => item.startsWith('mcp_servers=')).match(/url="([^"]+)"/)[1];
  const call = await connect(url, process.env.VIVARIUM_MCP_TOKEN);
  const branch = prompt.match(/branch id "([^"]+)"/)[1];
  await call('tools/list');
  await readStory(call, 'draft', branch);
  await call('tools/call', { name: 'read_branch', arguments: { branch } });
  await call('tools/call', { name: 'propose_draft', arguments: {
    prose: config.draft ?? 'Iris dejó el farol, dijo Codex.', advances: 'Iris deja el farol.', invented: 'Nada nuevo.', decided: 'Nada sin preguntar.',
  } });
}

async function review(prompt) {
  const server = args.find((item) => item.startsWith('mcp_servers='));
  const url = server.match(/url="([^"]+)"/)[1];
  const call = await connect(url, process.env.VIVARIUM_MCP_TOKEN);
  const branch = prompt.match(/branch id "([^"]+)"/)[1];
  const lenses = prompt.match(/Review these lenses in order: ([^.]+)\./)?.[1].split(', ') ?? [];
  await call('tools/list');
  await readStory(call, 'review', branch);
  const part = await call('tools/call', { name: 'read_branch', arguments: { branch } });
  if (part.isError) console.error('REFUSED', part.content[0].text);
  writeFileSync(file('codex-part'), JSON.stringify(part));
  // A second reading proposes under its first lens and goes on through the others, as one fresh run does.
  const second = prompt.startsWith('This is an independent second reading');
  for (const lens of second ? lenses.slice(0, 1) : lenses) await call('tools/call', { name: 'begin_lens', arguments: { lens } });
  // What the test has this Codex propose, and whether each proposal was refused.
  const refused = [];
  for (const proposal of proposals) {
    const result = await call('tools/call', { name: 'propose_comment', arguments: { branch, ...proposal } });
    refused.push(result?.isError === true);
  }
  if (proposals.length) writeFileSync(file('codex-proposals'), JSON.stringify(refused));
  if (config.hold) await released();
  if (second) for (const lens of lenses.slice(1)) await call('tools/call', { name: 'begin_lens', arguments: { lens } });
}

/** A reading the test holds: the first run waits for the first `let`, the second for the next, and `finish` lets every one go. */
async function released() {
  const run = existsSync(file('codex-count')) ? Number(readFileSync(file('codex-count'), 'utf8')) + 1 : 1;
  writeFileSync(file('codex-count'), String(run));
  const free = () => existsSync(file('codex-finish')) || (existsSync(file('codex-let')) && Number(readFileSync(file('codex-let'), 'utf8')) >= run);
  while (!free()) await new Promise((resolve) => setTimeout(resolve, 50));
}

/** What Codex reads of the story before it works, kept for the journeys to read. */
async function readStory(call, run, branch) {
  const read = async (name, arguments_ = {}) => {
    const reply = await call('tools/call', { name, arguments: arguments_ });
    if (reply.isError) throw new Error(`${name}: ${reply.content?.[0]?.text}`);
    return JSON.parse(reply.content[0].text);
  };
  const story = { state: await read('read_story_state'), voice: await read('read_voice'), documents: await read('read_work_document'),
    preferences: await read('read_preferences', { scene: 'intimidad' }), style: await read('read_style'),
    pack: await read('read_task_context', { task: PACK_TASKS[run], branch }) };
  writeFileSync(file(`codex-story-${run}`), JSON.stringify(story));
}

async function connect(url, token) {
  const headers = { accept: 'application/json, text/event-stream', 'content-type': 'application/json', authorization: `Bearer ${token}` };
  const post = (body) => fetch(url, { method: 'POST', headers, body: JSON.stringify({ jsonrpc: '2.0', ...body }), signal: AbortSignal.timeout(5000) });
  const reply = async (response) => {
    const body = await response.text();
    const data = body.split(/\r?\n/).find((line) => /^data:\s*\{/.test(line));
    return JSON.parse(data ? data.slice(5) : body).result;
  };
  const response = await post({ id: 1, method: 'initialize', params: {
    protocolVersion: '2025-11-25', capabilities: {}, clientInfo: { name: 'fake-codex', version: '1' },
  } });
  headers['mcp-protocol-version'] = (await reply(response)).protocolVersion;
  const sessionId = response.headers.get('mcp-session-id');
  if (sessionId) headers['mcp-session-id'] = sessionId;
  await post({ method: 'notifications/initialized' });
  let id = 1;
  return async (method, params) => reply(await post({ id: ++id, method, params }));
}
