// Installed as `codex` on the test's PATH, beside the fake Claude. It speaks the CLI's status and run
// protocols and calls no model: a run records the prompt it was given, reads the branch and begins each
// lens through Vivarium's tools as a review does, and completes.
import { existsSync, readFileSync, writeFileSync } from 'node:fs';

const file = (name) => new URL(name, import.meta.url);
const args = process.argv.slice(2);
const state = existsSync(file('codex.json')) ? JSON.parse(readFileSync(file('codex.json'))).state : 'connected';
const proposals = existsSync(file('codex.json')) ? JSON.parse(readFileSync(file('codex.json'))).proposals ?? [] : [];
const features = [
  ['shell_tool', 'stable', true], ['view_image', 'stable', true], ['memories', 'stable', true],
  ['mcp_connection_sharing', 'stable', true], ['sqlite', 'removed', true],
];

if (args[0] === 'features' && args[1] === 'list') {
  for (const [name, stage, enabled] of features) console.log(`${name.padEnd(40)} ${stage.padEnd(18)} ${enabled}`);
} else if (args.includes('status')) {
  console.error(state === 'connected' ? 'Logged in using ChatGPT' : 'Not logged in');
  process.exitCode = state === 'connected' ? 0 : 1;
} else if (args.includes('--version')) {
  console.log('codex-cli 0.174.0');
} else {
  const prompt = args.at(-1);
  writeFileSync(file('codex-run'), prompt);
  await review(prompt);
  console.log(JSON.stringify({ type: 'turn.completed', usage: { input_tokens: 1, output_tokens: 1 } }));
}

async function review(prompt) {
  const server = args.find((item) => item.startsWith('mcp_servers='));
  const url = server.match(/url="([^"]+)"/)[1];
  const call = await connect(url, process.env.VIVARIUM_MCP_TOKEN);
  const branch = prompt.match(/branch id "([^"]+)"/)[1];
  const lenses = prompt.match(/Review these lenses in order: ([^.]+)\./)?.[1].split(', ') ?? [];
  await call('tools/list');
  await call('tools/call', { name: 'read_branch', arguments: { branch } });
  for (const lens of lenses) await call('tools/call', { name: 'begin_lens', arguments: { lens } });
  // What the test has this Codex propose, and whether each proposal was refused.
  const refused = [];
  for (const proposal of proposals) {
    const result = await call('tools/call', { name: 'propose_comment', arguments: { branch, ...proposal } });
    refused.push(result?.isError === true);
  }
  if (proposals.length) writeFileSync(file('codex-proposals'), JSON.stringify(refused));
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
