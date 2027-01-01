// A note in the WebView (`editor-web/note-host.ts`): the same page as the writing screen's, asked for a note instead of a part.
import { forwardRef, useCallback, useEffect, useImperativeHandle, useRef } from 'react';
import { PixelRatio } from 'react-native';
import { WebView, type WebViewMessageEvent } from 'react-native-webview';

import type { Answer, FromEditor, NoteFailure, NoteShown, Scheme, ToEditor } from '../../editor-web/protocol';
import { EDITOR_HTML } from '../generated/editor-html';
import { useLook } from '../space/look-context';
import { gaveUp } from '../platform/record';
import { parseFromEditor, scriptFor } from './bridge';

export interface NoteWebHandle {
  send(message: ToEditor): void;
  /** The words she has selected, or none. */
  selectedWords(): Promise<string | null>;
}

export interface NoteWebEvents {
  readonly onTitle: (title: string) => void;
  readonly onPlace: (at: number, edits: Extract<FromEditor, { type: 'noteEdit' }>['edits'], held: Extract<FromEditor, { type: 'noteEdit' }>['held']) => void;
  readonly onMarks: (marks: Extract<FromEditor, { type: 'marks' }>) => void;
  readonly onFocus: (focused: boolean) => void;
  readonly onRetry: () => void;
}

interface Props extends NoteWebEvents {
  /** The note to show, read once for each `doc`; what she types afterwards stays in the page. */
  readonly note: () => Omit<NoteShown, 'scale'>;
  readonly doc: string;
  readonly failure: NoteFailure | null;
  /** The result of the search read here. */
  readonly found: Extract<ToEditor, { type: 'found' }>['mark'];
  readonly scheme: Scheme;
  readonly backgroundColor: string;
}

/** The system's text size over the usual one, held to what the page can lay out. */
export const textScale = (): number => Math.min(PixelRatio.getFontScale(), 2.4);

export const NoteWeb = forwardRef<NoteWebHandle, Props>(function NoteWeb(props, ref) {
  const { doc, failure, found, scheme, backgroundColor } = props;
  const web = useRef<WebView<object>>(null);
  const ready = useRef(false);
  const waiting = useRef(new Map<number, (answer: Answer | null) => void>());
  const counter = useRef(0);
  const { text } = useLook();
  const latest = useRef({ ...props, text });
  latest.current = { ...props, text };

  const send = useCallback((message: ToEditor) => {
    if (ready.current) web.current?.injectJavaScript(scriptFor(message));
  }, []);

  /** Everything the page needs to draw the note as it is now; what changes later is sent by itself. */
  const show = useCallback(() => {
    const now = latest.current;
    send({ type: 'scheme', scheme: now.scheme });
    send({ type: 'text', text: now.text });
    send({ type: 'note', note: { ...now.note(), scale: textScale() } });
    send({ type: 'failed', failure: now.failure });
    send({ type: 'found', mark: now.found });
  }, [send]);

  useImperativeHandle(
    ref,
    () => ({
      send,
      selectedWords: () =>
        new Promise((resolve) => {
          if (!ready.current) return resolve(null);
          counter.current += 1;
          waiting.current.set(counter.current, (answer) => resolve(answer?.kind === 'selection' ? (answer.selection?.quote ?? null) : null));
          send({ type: 'ask', request: counter.current, question: { kind: 'selection' } });
        }),
    }),
    [send],
  );

  useEffect(() => show(), [doc, show]);
  useEffect(() => send({ type: 'scheme', scheme }), [scheme, send]);
  useEffect(() => send({ type: 'text', text }), [text, send]);
  useEffect(() => send({ type: 'failed', failure }), [failure, send]);
  useEffect(() => send({ type: 'found', mark: found }), [found, send]);

  const answered = (request: number | null, answer: Answer | null) => {
    waiting.current.get(request ?? 0)?.(answer);
    waiting.current.delete(request ?? 0);
  };

  const onMessage = (event: WebViewMessageEvent) => {
    const message = parseFromEditor(event.nativeEvent.data);
    if (!message) return;
    const now = latest.current;
    if (message.type === 'ready') {
      ready.current = true;
      show();
    } else if (message.type === 'noteTitle') now.onTitle(message.title);
    else if (message.type === 'noteEdit') now.onPlace(message.at, message.edits, message.held);
    else if (message.type === 'marks') now.onMarks(message);
    else if (message.type === 'focus') now.onFocus(message.focused);
    else if (message.type === 'retry') now.onRetry();
    else if (message.type === 'answer') answered(message.request, message.answer);
    else if (message.type === 'error') {
      gaveUp('note-page');
      answered(message.request, null);
    }
  };

  /** iOS closed the page's process: it comes back empty, and is given the note as the store holds it. */
  const lost = () => {
    ready.current = false;
    for (const answer of waiting.current.values()) answer(null);
    waiting.current.clear();
    web.current?.reload();
  };

  return (
    <WebView<object>
      ref={web}
      testID="note-web"
      source={{ html: EDITOR_HTML }}
      originWhitelist={['about:*']}
      onMessage={onMessage}
      onContentProcessDidTerminate={lost}
      hideKeyboardAccessoryView
      keyboardDisplayRequiresUserAction={false}
      automaticallyAdjustContentInsets={false}
      contentInsetAdjustmentBehavior="never"
      dataDetectorTypes="none"
      bounces={false}
      overScrollMode="never"
      style={{ flex: 1, backgroundColor }}
      containerStyle={{ backgroundColor }}
    />
  );
});
