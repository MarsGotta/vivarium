// Read the real macOS pasteboard, including its HTML flavor, without opening another app window.
import { execFileSync } from 'node:child_process';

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
export const saveClipboard = () => {
  const snapshot = pasteboard('snapshot');
  return () => pasteboard('restore', snapshot);
};
