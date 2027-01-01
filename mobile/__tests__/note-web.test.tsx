// What the page of a note is told while it is open: the type she chooses in Ajustes reaches it, and her note is not loaded again. And what
// it could not answer.
import { createRef } from 'react';
import renderer, { act } from 'react-test-renderer';

import type { NoteWebHandle } from '../src/editor/NoteWeb';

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
jest.mock('../src/space/look-context', () => ({ useLook: () => ({ text: mockText }) }));
const mockNoted: string[] = [];
jest.mock('../src/platform/record', () => ({ gaveUp: (what: string) => void mockNoted.push(what) }));

// eslint-disable-next-line @typescript-eslint/no-require-imports
const { NoteWeb } = require('../src/editor/NoteWeb') as typeof import('../src/editor/NoteWeb');

const nothing = () => undefined;
const labels = { title: '', text: '', placeholder: '', question: '', answer: '' };
const held = createRef<NoteWebHandle>();
const page = () => (
  <NoteWeb ref={held} doc="mareas/faro/0" note={() => ({ title: 'El faro', places: [], labels, startTitle: false })} failure={null} found={null} scheme="light" backgroundColor="#fff" onTitle={nothing} onPlace={nothing} onMarks={nothing} onFocus={nothing} onRetry={nothing} />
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

it('tells who asked for the words she selected that there are none when the page cannot say them, and the error is noted', async () => {
  const says = (message: object) => act(() => mockMessage({ nativeEvent: { data: JSON.stringify(message) } }));
  act(() => void renderer.create(page()));
  says({ type: 'ready' });
  const asked = held.current!.selectedWords();
  says({ type: 'error', request: 1, message: 'the text cannot be read' });
  expect(await asked).toBeNull();
  expect(mockNoted).toEqual(['note-page']);
});
