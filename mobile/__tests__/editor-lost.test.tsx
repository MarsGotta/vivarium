// What the editor's view does when iOS ends the WebView's process: nothing asked of the dead page is left waiting.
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
jest.mock('../src/lib/look-context', () => ({ useLook: () => ({ text: {} }) }));

// eslint-disable-next-line @typescript-eslint/no-require-imports
const { EditorView } = require('../src/editor/EditorView') as typeof import('../src/editor/EditorView');
const say = (m: object) => act(() => mockProps.onMessage({ nativeEvent: { data: JSON.stringify(m) } }));

it('fails what was in flight when the page process died, tells the screen, and answers again', async () => {
  const ref = createRef<import('../src/editor/EditorView').EditorHandle>();
  const lost = jest.fn();
  act(() => {
    renderer.create(<EditorView ref={ref} blocks={[]} scheme="light" backgroundColor="#fff" onLost={lost} />);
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
