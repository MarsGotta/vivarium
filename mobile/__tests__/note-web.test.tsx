// What the page of a note is told while it is open: the type she chooses in Ajustes reaches it, and her note is not loaded again.
import renderer, { act } from 'react-test-renderer';

const mockInjected: string[] = [];
let mockMessage: (event: unknown) => void;
let mockText = { font: 'literata', size: 18 };
jest.mock('react-native-webview', () => {
  // eslint-disable-next-line @typescript-eslint/no-require-imports
  const React = require('react') as typeof import('react');
  return {
    WebView: React.forwardRef((props: { onMessage: (event: unknown) => void }, ref) => {
      mockMessage = props.onMessage;
      React.useImperativeHandle(ref, () => ({ injectJavaScript: (script: string) => mockInjected.push(script), reload: () => undefined }));
      return null;
    }),
  };
});
jest.mock('../src/generated/editor-html', () => ({ EDITOR_HTML: '' }));
jest.mock('../src/lib/look-context', () => ({ useLook: () => ({ text: mockText }) }));

// eslint-disable-next-line @typescript-eslint/no-require-imports
const { NoteWeb } = require('../src/editor/NoteWeb') as typeof import('../src/editor/NoteWeb');

const nothing = () => undefined;
const labels = { title: '', text: '', placeholder: '', question: '', answer: '' };
const page = () => (
  <NoteWeb doc="mareas/faro/0" note={() => ({ title: 'El faro', places: [], labels, startTitle: false })} failure={null} found={null} scheme="light" backgroundColor="#fff" onTitle={nothing} onPlace={nothing} onMarks={nothing} onFocus={nothing} onRetry={nothing} />
);
const told = (type: string) => mockInjected.filter((script) => script.includes(type));

it('is given the type she chose while it was open, and nothing else', () => {
  let tree!: renderer.ReactTestRenderer;
  act(() => void (tree = renderer.create(page())));
  act(() => mockMessage({ nativeEvent: { data: JSON.stringify({ type: 'ready' }) } }));
  mockInjected.length = 0;
  mockText = { font: 'inter', size: 22 };
  act(() => tree.update(page()));
  expect(mockInjected).toHaveLength(1);
  expect(told('inter')).toHaveLength(1);
});
