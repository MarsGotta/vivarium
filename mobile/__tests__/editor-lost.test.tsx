// What the editor's view sends its page, and what it does when iOS ends the WebView's process: nothing asked of the dead page is
// left waiting.
import { createRef } from 'react';
import renderer, { act } from 'react-test-renderer';

const mockInjected: string[] = [];
let mockProps: { onMessage: (e: unknown) => void; onContentProcessDidTerminate: () => void };
jest.mock('react-native-webview', () => {
  // eslint-disable-next-line @typescript-eslint/no-require-imports
  const React = require('react') as typeof import('react');
  return {
    WebView: React.forwardRef((props: never, ref) => {
      mockProps = props;
      React.useImperativeHandle(ref, () => ({ injectJavaScript: (s: string) => mockInjected.push(s), reload: () => undefined }));
      return null;
    }),
  };
});
jest.mock('../src/generated/editor-html', () => ({ EDITOR_HTML: '' }));
jest.mock('../src/space/look-context', () => ({ useLook: () => ({ text: {} }) }));

// eslint-disable-next-line @typescript-eslint/no-require-imports
const { EditorView } = require('../src/editor/EditorView') as typeof import('../src/editor/EditorView');
const say = (m: object) => act(() => mockProps.onMessage({ nativeEvent: { data: JSON.stringify(m) } }));

it('fails what was in flight when the page process died, tells the screen, and answers again', async () => {
  const ref = createRef<import('../src/editor/EditorView').EditorHandle>();
  const lost = jest.fn();
  act(() => {
    renderer.create(<EditorView ref={ref} shown={{ key: 'w/a.md', blocks: [], verse: false }} scheme="light" backgroundColor="#fff" onLost={lost} />);
  });
  say({ type: 'ready' });
  const save = ref.current!.edits();
  const question = ref.current!.ask({ kind: 'selection' });
  const load = ref.current!.load([]);
  const failed = Promise.all([save, question, load].map((asked) => expect(asked).rejects.toThrow('closed')));
  act(() => mockProps.onContentProcessDidTerminate());
  await failed;
  expect(lost).toHaveBeenCalledTimes(1);
  mockInjected.length = 0;
  say({ type: 'ready' });
  const again = ref.current!.edits();
  const request = /request\\*":(\d+)/.exec(mockInjected[mockInjected.length - 1]!)![1];
  say({ type: 'edits', request: Number(request), edits: [], typed: 0, review: null });
  await expect(again).resolves.toMatchObject({ edits: [] });
});

it('fails what the page could not answer, so that it can be asked again', async () => {
  const ref = createRef<import('../src/editor/EditorView').EditorHandle>();
  act(() => void renderer.create(<EditorView ref={ref} shown={null} scheme="light" backgroundColor="#fff" />));
  say({ type: 'ready' });
  const save = expect(ref.current!.edits()).rejects.toThrow('cannot be read');
  const question = expect(ref.current!.ask({ kind: 'selection' })).rejects.toThrow('cannot be read');
  for (const request of [1, 2]) say({ type: 'error', request, message: 'the text cannot be read' });
  await Promise.all([save, question]);
});

/** What was sent to the page about its text, in order. */
const sent = () => mockInjected
  .map((script) => JSON.parse(JSON.parse(/receive\((.*)\);true;$/.exec(script)![1]!) as string) as { type: string; text: number; verse?: boolean })
  .filter(({ type }) => type === 'load' || type === 'follow');

const words = (text: string) => [{ kind: 'paragraph' as const, id: 'b0', runs: [{ text, bold: false, italic: false }] }] as never;

it('gives a new page her words over what the engine holds, and says of which text each answer is', () => {
  const hers = { key: '1', blocks: words('Voz cercana, sin adornos.'), verse: false, over: words('Voz cercana.') };
  const other = { key: '2', blocks: words('Otra parte.'), verse: false };
  const said = jest.fn();
  const view = (shown: typeof hers | typeof other) => <EditorView shown={shown} onEdits={said} scheme="light" backgroundColor="#fff" />;
  mockInjected.length = 0;
  let tree!: renderer.ReactTestRenderer;
  act(() => void (tree = renderer.create(view(hers))));
  act(() => mockProps.onContentProcessDidTerminate());
  say({ type: 'ready' });
  expect(sent()).toMatchObject([{ type: 'load', blocks: hers.blocks, over: hers.over }]);
  const { text } = sent()[0]!;
  const edits = { type: 'edits', text, request: null, edits: [], typed: 1, review: null };
  say(edits);
  expect(said.mock.lastCall[0].shown).toBe(hers);
  act(() => tree.update(view(other)));
  // Sent by the page before it took the other text.
  say(edits);
  expect(said.mock.lastCall[0].shown).toBeNull();
  say({ ...edits, text: sent()[1]!.text });
  expect(said.mock.lastCall[0].shown).toBe(other);
});

it('sends the page its text once, whatever else of the screen changes, and again only when the text was read again', () => {
  const first = { key: 'w/tono.md', blocks: words('Voz cercana.'), verse: false };
  let tree!: renderer.ReactTestRenderer;
  const show = (shown: typeof first, part?: { textOnly: boolean; dash: boolean }) =>
    act(() => {
      const view = <EditorView shown={shown} part={part} scheme="light" backgroundColor="#fff" />;
      if (tree) tree.update(view);
      else tree = renderer.create(view);
    });
  show(first);
  mockInjected.length = 0;
  say({ type: 'ready' });
  expect(sent()).toMatchObject([{ type: 'load', verse: false }]);
  // The part went from the tree and came back: nothing of it is about her text.
  show(first, { textOnly: false, dash: true });
  show(first);
  expect(sent()).toHaveLength(1);
  show({ ...first, blocks: words('Voz cercana, sin adornos.') });
  show({ ...first, key: 'otra/tono.md' });
  show({ ...first, key: 'otra/tono.md', verse: true });
  expect(sent().slice(1)).toMatchObject([{ type: 'follow' }, { type: 'load', verse: false }, { type: 'load', verse: true }]);
});
