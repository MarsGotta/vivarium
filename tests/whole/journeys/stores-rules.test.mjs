// A screen may read from the engine what only it shows; whatever writes goes through the store of its domain, which saves what
// waits, passes the revision and takes the new one. Which commands only read is said by the app, in the test of its commands:
// this reads the names from it, opens no app, and fails when a screen or a shared piece asks for one of the others.
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';

const ROOT = path.resolve(import.meta.dirname, '../../..');
const UI = path.join(ROOT, 'ui/src');
const COMMANDS = readFileSync(path.join(ROOT, 'src-tauri/src/commands/proposable.rs'), 'utf8');

/** The words of one of the app's lists: a text of names, or the first name of each pair. */
const listed = (name) => COMMANDS.match(new RegExp(`const ${name}: &str = "([^"]*)"`))[1].split(/[\s\\]+/).filter(Boolean);
const pairs = [...COMMANDS.match(/const PROPOSED[^=]*= \[([\s\S]*?)\n\];/)[1].matchAll(/\(\s*"(\w+)",/g)].map(([, name]) => name);

const reads = new Set(listed('READS'));
const byName = [...COMMANDS.match(/const PREFIXES[^=]*= \[([\s\S]*?)\];/)[1].matchAll(/"(\w+)"/g)].map(([, prefix]) => prefix);
/** A command the app's table gives a line does something, whatever it is called. */
const acts = new Set([...pairs, ...['QUESTION', 'TO_COME', 'LEFT_OUT'].flatMap(listed)]);
const writes = (command) => acts.has(command) || !(reads.has(command) || byName.some((prefix) => command.startsWith(prefix)));

const sources = (folder) => readdirSync(path.join(UI, folder), { withFileTypes: true, recursive: true })
  .filter((entry) => entry.isFile() && entry.name.endsWith('.ts'))
  .map((entry) => path.join(entry.parentPath, entry.name));

/** The commands behind each function of the typed client. One that only listens or speaks to the windows has none. */
const CLIENT = new Map(sources('engine/client').flatMap((file) => {
  const text = readFileSync(file, 'utf8');
  const entries = [...text.matchAll(/^ {2}(\w+): /gm)];
  return entries.map((entry, at) => {
    const body = text.slice(entry.index, entries[at + 1]?.index);
    return [entry[1], [...body.matchAll(/\b(?:call|sendFiles?)(?:<[^()]*>)?\(\s*'(\w+)'/g)].map(([, command]) => command)];
  });
}));

/** The functions of the client a file asks for, under whatever name it holds the engine. */
function asked(text) {
  const holders = [...text.matchAll(/(\w+)\s*(?:=\s*inject\(Engine\)|:\s*Engine\b)/g)].map(([, name]) => name);
  const through = [...new Set(holders), 'inject\\(Engine\\)'].join('|');
  return [...text.matchAll(new RegExp(`(?:\\b|(?=inject))(?:${through})\\s*\\??\\.\\s*(\\w+)`, 'g'))].map(([, name]) => name);
}

test('the lists of the app and the functions of the client were read', () => {
  assert.ok(reads.size > 100 && acts.size > 200 && CLIENT.size > 400, `${reads.size} reads, ${acts.size} that act, ${CLIENT.size} functions`);
  assert.deepEqual(asked('const engine = inject(Engine); this.engine\n  .saveRoot(); inject(Engine).addLink()'), ['saveRoot', 'addLink']);
});

test('a screen or a shared piece writes only through a store', () => {
  const found = ['features', 'shared'].flatMap(sources).flatMap((file) => {
    const names = asked(readFileSync(file, 'utf8')).filter((name) => (CLIENT.get(name) ?? []).some(writes));
    return [...new Set(names)].map((name) => `${path.relative(UI, file)}: ${name}`);
  }).sort();
  assert.deepEqual(found, [], 'these write without a store');
});
