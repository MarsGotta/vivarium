// The engine tells the windows what changed by events that travel by name, and no compiler sees both ends. This reads the names the
// app sends and the ones the interface listens to, opens no app, and fails when one of them has nobody at the other end.
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';

const ROOT = path.resolve(import.meta.dirname, '../../..');
const APP = path.join(ROOT, 'src-tauri/src');
const CLIENT = path.join(ROOT, 'ui/src/engine');

function text(folder, kind) {
  return readdirSync(folder, { withFileTypes: true, recursive: true })
    .filter((entry) => entry.isFile() && entry.name.endsWith(kind))
    .map((entry) => readFileSync(path.join(entry.parentPath, entry.name), 'utf8'))
    .join('\n');
}

const names = (source, pattern) => new Set([...source.matchAll(pattern)].map(([, name]) => name));

const client = text(CLIENT, '.ts');
const heard = names(client, /\blisten(?:<[^(]*>)?\(\s*'([a-z-]+)'/g);
const said = names(readFileSync(path.join(APP, 'events.rs'), 'utf8'), /\bsay\(\s*&?handle,\s*"([a-z-]+)"/g);

test('every event of the engine that the app sends has somebody who listens to it', () => {
  assert.ok(said.size > 20, `the events were read: ${said.size}`);
  assert.deepEqual([...said].filter((name) => !heard.has(name)), []);
});

test('every event the interface listens to is sent by somebody', () => {
  const app = names(text(APP, '.rs'), /"([a-z]+(?:-[a-z]+)*)"/g);
  const windows = names(client, /\bemit\(\s*'([a-z-]+)'/g); // one window tells the others
  assert.deepEqual([...heard].filter((name) => !app.has(name) && !windows.has(name)), []);
});
