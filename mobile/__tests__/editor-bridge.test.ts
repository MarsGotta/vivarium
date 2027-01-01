import type { Block } from '../src/platform/blocks';
import { parseFromEditor, scriptFor } from '../src/editor/bridge';
import { chunkText, differingChunks, sameBytes, utf8Bytes } from '../src/e2e/proof';

describe('the message channel to the editor page', () => {
  it('hands the page exactly the message it was given, whatever the author wrote', () => {
    const hostile = 'Dijo: "no", \\ y </script> ` ${x}     \'\' 😀 — «¿qué?»';
    const blocks: Block[] = [{ kind: 'paragraph', id: 'b0', runs: [{ text: hostile, bold: false, italic: false, strike: false, code: false, link: null }] }];
    let received = '';
    const script = scriptFor({ type: 'load', text: 1, blocks, verse: false });
    // eslint-disable-next-line no-new-func
    new Function('window', script)({ vivariumEditor: { receive: (json: string) => (received = json) } });
    expect(JSON.parse(received)).toEqual({ type: 'load', text: 1, blocks, verse: false });
    expect(script.endsWith(';true;')).toBe(true);
  });

  it('knows the page\'s messages and nothing else', () => {
    expect(parseFromEditor('{"type":"ready"}')).toEqual({ type: 'ready' });
    expect(parseFromEditor('{"type":"edits","request":null,"edits":[],"typed":1}')).toMatchObject({ type: 'edits' });
    expect(parseFromEditor('{"type":"navigate"}')).toBeNull();
    expect(parseFromEditor('[]')).toBeNull();
    expect(parseFromEditor('not json')).toBeNull();
  });
});

describe('the proof run\'s helpers', () => {
  const bytes = (text: string) => utf8Bytes(text);

  it('encodes UTF-8 exactly, keeping a byte order mark', () => {
    expect(Array.from(new Uint8Array(bytes('abc')))).toEqual([97, 98, 99]);
    expect(Array.from(new Uint8Array(bytes('—¿ñ')))).toEqual([0xe2, 0x80, 0x94, 0xc2, 0xbf, 0xc3, 0xb1]);
    expect(Array.from(new Uint8Array(bytes('\u{1F600}')))).toEqual([0xf0, 0x9f, 0x98, 0x80]);
    expect(Array.from(new Uint8Array(bytes('\uFEFFa')))).toEqual([0xef, 0xbb, 0xbf, 97]);
    expect(Buffer.from(bytes('Sí. «¡Que no!» —dijo 😀')).equals(Buffer.from('Sí. «¡Que no!» —dijo 😀', 'utf8'))).toBe(true);
  });

  it('compares bytes', () => {
    expect(sameBytes(bytes('ab'), bytes('ab'))).toBe(true);
    expect(sameBytes(bytes('ab'), bytes('ac'))).toBe(false);
    expect(sameBytes(bytes('ab'), bytes('abc'))).toBe(false);
  });

  it('finds the chunks in which two texts differ, and says them', () => {
    expect(differingChunks(bytes('a\n\nb\n\nc'), bytes('a\n\nb\n\nc'))).toEqual([]);
    expect(differingChunks(bytes('a\n\nb\n\nc'), bytes('a\n\nb x\n\nc'))).toEqual([1]);
    expect(differingChunks(bytes('a\r\n\r\nb'), bytes('a\r\n\r\nb\r\n\r\nc'))).toEqual([2]);
    expect(chunkText(bytes('a\n\nSí —dijo'), 1)).toBe('Sí —dijo');
    expect(chunkText(bytes('a'), 3)).toBeNull();
  });
});
