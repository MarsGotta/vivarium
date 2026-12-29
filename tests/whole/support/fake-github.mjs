// A GitHub of the journeys' own, on 127.0.0.1: the sign-in with a code and the few questions the app asks, with bare repositories in
// a temporary folder for what it keeps. Only a debug build can be pointed at it; nothing reaches the network.
import { mkdirSync, readFileSync } from 'node:fs';
import { createServer } from 'node:http';
import path from 'node:path';
import { folderFor } from './cloud.mjs';
import { git } from './space.mjs';

export const CODE = 'WXYZ-1234';

export async function fakeGithub(t) {
  const folder = folderFor(t, 'github');
  const state = { answers: [], repos: [], given: 0, installed: true };
  const repository = ({ name }) => ({ name, owner: { login: 'nora' }, private: true, html_url: path.join(folder, 'nora', name) });
  const token = () => {
    const answer = state.answers.shift() ?? 'authorization_pending';
    if (answer !== 'granted') return { error: answer };
    state.given += 1;
    return { access_token: `ghu_access_${state.given}`, expires_in: 28_800, refresh_token: `ghr_refresh_${state.given}`, refresh_token_expires_in: 15_897_600, token_type: 'bearer' };
  };
  const holds = (name) => {
    try {
      git(path.join(folder, 'nora', name), 'cat-file', '-e', 'main:vivarium.yml');
      return true;
    } catch {
      return false;
    }
  };
  const create = ({ name }) => {
    if (!state.installed) return [403, { message: 'Resource not accessible by integration' }];
    if (state.repos.some((repo) => repo.name === name)) return [422, { message: 'Repository creation failed.' }];
    const at = path.join(folder, 'nora', name);
    mkdirSync(at, { recursive: true });
    git(at, 'init', '-q', '--bare', '-b', 'main');
    git(at, 'config', 'uploadpack.allowFilter', 'true');
    state.repos.push({ name });
    return [201, repository({ name })];
  };
  const api = (line, body) => {
    if (line === 'GET /user') return [200, { login: 'nora' }];
    if (line === 'POST /user/repos') return create(JSON.parse(body));
    if (line === 'GET /user/installations') return [200, { installations: [{ id: 7 }] }];
    if (line === 'GET /user/installations/7/repositories') return [200, { repositories: state.repos.map(repository) }];
    const [, name, contents] = /^GET \/repos\/nora\/([^/]+)(\/contents\/vivarium\.yml)?$/.exec(line) ?? [];
    const known = state.repos.find((repo) => repo.name === name);
    if (!known || (contents && !holds(name))) return [404, { message: 'Not Found' }];
    return [200, contents ? { type: 'file' } : repository(known)];
  };
  const server = createServer(async (request, response) => {
    let body = '';
    for await (const chunk of request) body += chunk;
    const line = `${request.method} ${request.url.split('?')[0]}`;
    let answer;
    if (line === 'POST /login/device/code') {
      answer = [200, { device_code: 'device-code', user_code: CODE, verification_uri: `${address}/login/device`, expires_in: 9000, interval: 5 }];
    } else if (line === 'POST /login/oauth/access_token') answer = [200, token()];
    else answer = api(line, body);
    response.writeHead(answer[0], { 'content-type': 'application/json' });
    response.end(JSON.stringify(answer[1]));
  });
  await new Promise((done) => server.listen(0, '127.0.0.1', done));
  t.after(() => server.close());
  const address = `http://127.0.0.1:${server.address().port}`;
  const opened = path.join(folder, 'opened.log');
  return {
    /** What each question about the code gets from now on. */
    answer: (...answers) => state.answers.push(...answers),
    copyOf: (name) => path.join(folder, 'nora', name),
    /** Whether the App is in her account: entering with the code does not put it there. */
    installed: (is) => { state.installed = is; },
    names: () => state.repos.map((repo) => repo.name),
    opened: () => readFileSync(opened, 'utf8'),
    env: { VIVARIUM_DEBUG_GITHUB: address, VIVARIUM_DEBUG_GITHUB_REPOS: folder, VIVARIUM_DEBUG_OPENER_LOG: opened },
  };
}
