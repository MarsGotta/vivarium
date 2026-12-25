// Read the real macOS pasteboard, including its HTML flavor, without opening another app window.
import { execFileSync, spawn } from 'node:child_process';
import { once } from 'node:events';
import { tmpdir } from 'node:os';
import path from 'node:path';

const script = `
ObjC.import('AppKit');
const board = $.NSPasteboard.generalPasteboard;
const input = () => ObjC.unwrap($.NSString.alloc.initWithDataEncoding(
  $.NSFileHandle.fileHandleWithStandardInput.readDataToEndOfFile, $.NSUTF8StringEncoding));
const string = (type) => {
  const data = board.dataForType(type);
  if (!data || data.isNil()) return null;
  return ObjC.unwrap($.NSString.alloc.initWithDataEncoding(data, $.NSUTF8StringEncoding));
};

function run([action]) {
  if (action === 'read') return JSON.stringify({ plain: string($.NSPasteboardTypeString), html: string($.NSPasteboardTypeHTML) });
  if (action === 'snapshot') {
    return JSON.stringify((ObjC.unwrap(board.pasteboardItems) || []).map((item) =>
      ObjC.unwrap(item.types).flatMap((type) => {
        const data = item.dataForType(type);
        return data.isNil() ? [] : [[ObjC.unwrap(type), ObjC.unwrap(data.base64EncodedStringWithOptions(0))]];
      })));
  }
  board.clearContents;
  if (action === 'seed') return board.setStringForType(input(), $.NSPasteboardTypeString);
  const items = JSON.parse(input()).map((types) => {
    const item = $.NSPasteboardItem.alloc.init;
    for (const [type, base64] of types) {
      item.setDataForType($.NSData.alloc.initWithBase64EncodedStringOptions(base64, 0), type);
    }
    return item;
  });
  if (items.length) board.writeObjects($(items));
}
`;

function pasteboard(action, input = '') {
  return execFileSync('/usr/bin/osascript', ['-l', 'JavaScript', '-e', script, action], {
    input,
    encoding: 'utf8',
    maxBuffer: 32 * 1024 * 1024,
  });
}

export const clipboard = () => JSON.parse(pasteboard('read'));
export const seedClipboard = (text) => pasteboard('seed', text);
/** Leaves the pasteboard with nothing in it. */
export const emptyClipboard = () => pasteboard('restore', '[]');

/** Snapshot and restore under a lock shared by every test using the macOS pasteboard. */
export async function saveClipboard() {
  const file = path.join(tmpdir(), 'vivarium-whole-pasteboard.lock');
  // The child holds the lock until the runner closes its stdin, even if the runner exits early.
  const lock = spawn('/usr/bin/lockf', ['-k', file, '/bin/sh', '-c', 'printf ready; exec /bin/cat >/dev/null'], {
    stdio: ['pipe', 'pipe', 'inherit'],
  });
  const exited = once(lock, 'close');
  const release = async () => {
    lock.stdin.end();
    await exited;
  };
  try {
    await Promise.race([
      once(lock.stdout, 'data'),
      exited.then(([code]) => { throw new Error(`The pasteboard lock exited before acquisition (${code})`); }),
    ]);
    const snapshot = pasteboard('snapshot');
    return async () => {
      try {
        pasteboard('restore', snapshot);
      } finally {
        await release();
      }
    };
  } catch (error) {
    await release();
    throw error;
  }
}
