// gdd:quiet-3 — the judge the release gate uses to tell whether the code that reads a debug-only setting
// is compiled only into debug builds (gdd/checks/lib/cfg-guard.mjs). It is tried on Rust source written
// for the purpose: what it must accept, and each way of reading a setting that it must refuse.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { after, test } from 'node:test';
import { fileURLToPath } from 'node:url';

const JUDGE = fileURLToPath(new URL('./cfg-guard.mjs', import.meta.url));
const NAME = 'VIVARIUM_DEBUG_WINDOW';
const dirs = [];
after(() => dirs.forEach((dir) => rmSync(dir, { recursive: true, force: true })));

/** Writes `files` (name → source) in a new folder and returns what the judge says: its exit code and its lines. */
function judge(files, { require = false } = {}) {
  const dir = mkdtempSync(path.join(tmpdir(), 'cfg-guard-'));
  dirs.push(dir);
  mkdirSync(path.join(dir, 'src'));
  for (const [name, source] of Object.entries(files)) writeFileSync(path.join(dir, 'src', name), source);
  try {
    const out = execFileSync('node', [JUDGE, ...(require ? ['--require-one'] : []), NAME, path.join(dir, 'src')], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });
    return { code: 0, lines: out.split('\n').filter(Boolean).map((l) => l.replace(`${dir}${path.sep}src${path.sep}`, '')) };
  } catch (error) {
    return { code: error.status, lines: String(error.stdout).split('\n').filter(Boolean).map((l) => l.replace(`${dir}${path.sep}src${path.sep}`, '')) };
  }
}

const READ = `std::env::var("${NAME}")`;

test('accepts a read under #[cfg(debug_assertions)] on the function, on the statement, on a block, or with other conditions that need it', () => {
  const source = `
#[cfg(debug_assertions)]
fn on_function() -> Option<String> {
    match ${READ}.as_deref() { Ok("offscreen") => Some("{".into()), _ => None }
}
fn on_statement() {
    #[cfg(debug_assertions)]
    let _x = ${READ};
}
fn on_block() {
    #[cfg(debug_assertions)]
    {
        let _x = r#"${NAME}"#;
    }
}
#[cfg(all(debug_assertions, feature = "e2e-webdriver"))]
fn with_feature() { let _ = ${READ}; }
`;
  assert.deepEqual(judge({ 'main.rs': source }, { require: true }), { code: 0, lines: [] });
});

test('accepts a read in a file that only debug builds hold: its own #![cfg], or a module declared under #[cfg(debug_assertions)]', () => {
  assert.deepEqual(
    judge({ 'main.rs': '#[cfg(debug_assertions)]\nmod window;\nfn main() {}\n', 'window.rs': `pub fn read() { let _ = ${READ}; }\n` }, { require: true }),
    { code: 0, lines: [] },
  );
  assert.deepEqual(
    judge({ 'main.rs': 'mod window;\nfn main() {}\n', 'window.rs': `#![cfg(debug_assertions)]\npub fn read() { let _ = ${READ}; }\n` }, { require: true }),
    { code: 0, lines: [] },
  );
});

test('refuses each read that a release build compiles, naming its file and line', () => {
  const source = `
fn plain() { let _ = ${READ}; }
#[cfg(not(debug_assertions))]
fn release_only() { let _ = ${READ}; }
#[cfg(any(debug_assertions, test))]
fn or_test() { let _ = ${READ}; }
#[cfg(feature = "e2e-webdriver")]
fn feature_only() { let _ = ${READ}; }
fn runtime() { if cfg!(debug_assertions) { let _ = ${READ}; } }
#[cfg(debug_assertions)]
fn guarded_but_after_it() {}
fn after_a_guarded_item() { let _ = ${READ}; }
`;
  assert.deepEqual(judge({ 'main.rs': source }), {
    code: 1,
    lines: ['main.rs:2', 'main.rs:4', 'main.rs:6', 'main.rs:8', 'main.rs:9', 'main.rs:12'].map((at) => `${at}: ${NAME}`),
  });
});

test('refuses a read in a module that nothing guards, and ignores the name in a comment', () => {
  assert.deepEqual(
    judge({ 'main.rs': `mod window;\n// ${NAME} is read in window.rs\nfn main() {}\n`, 'window.rs': `pub fn read() { let _ = ${READ}; }\n` }),
    { code: 1, lines: [`window.rs:1: ${NAME}`] },
  );
  assert.deepEqual(judge({ 'main.rs': `// ${NAME}\n/* ${NAME} */\nfn main() {}\n` }), { code: 0, lines: [] });
});

test('says so when nothing reads the name and one read is required', () => {
  assert.deepEqual(judge({ 'main.rs': 'fn main() {}\n' }, { require: true }), { code: 2, lines: [] });
});

test('scans when the checkout path holds spaces (the judge once exited 0 without reading anything)', () => {
  const dir = mkdtempSync(path.join(tmpdir(), 'cfg guard spaces-'));
  dirs.push(dir);
  const lib = path.join(dir, 'my checkout', 'gdd', 'checks', 'lib');
  const src = path.join(dir, 'my checkout', 'src');
  mkdirSync(lib, { recursive: true });
  mkdirSync(src, { recursive: true });
  const copy = path.join(lib, 'cfg-guard.mjs');
  copyFileSync(JUDGE, copy);
  writeFileSync(path.join(src, 'main.rs'), `fn main() { let _ = ${READ}; }\n`);
  const run = (...args) => {
    try {
      return { code: 0, out: execFileSync('node', [copy, ...args], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] }) };
    } catch (error) {
      return { code: error.status, out: String(error.stdout) };
    }
  };
  const outside = run(NAME, src);
  assert.equal(outside.code, 1);
  assert.match(outside.out, /main\.rs:1: VIVARIUM_DEBUG_WINDOW/);
  assert.equal(run('--require-one', 'NOT_THERE', src).code, 2);
});
