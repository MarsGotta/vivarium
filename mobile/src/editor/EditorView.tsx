// The desktop's editor in a WebView (`editor-web/`, bundled into `src/generated/editor-html.ts`), behind a typed message channel.
// This component knows nothing of Markdown: blocks go in and block edits come out, the engine's own payloads.
import { forwardRef, useCallback, useEffect, useImperativeHandle, useRef } from 'react';
import { WebView, type WebViewMessageEvent } from 'react-native-webview';

import type { Answer, FromEditor, HeldBlock, Question, Scheme, SpellingTarget, ToEditor } from '../../editor-web/protocol';
import type { VersionChoice } from '../../editor-web/versions';
import type { CommentEditState } from '@engine/bindings';
import { EDITOR_HTML } from '../generated/editor-html';
import { useLook } from '../space/look-context';
import { gaveUp } from '../platform/record';
import type { Block, BlockEdit } from '../platform/blocks';
import { parseFromEditor, scriptFor } from './bridge';

export interface EditorHandle {
  /** Sends one message once the page is ready. */
  send(message: ToEditor): void;
  /** Shows these blocks in place of the text; resolves when the page has taken them. */
  load(blocks: readonly Block[], verse?: boolean): Promise<void>;
  /** The blocks as the editor holds them now, and where the comments sit in them. */
  edits(): Promise<Held>;
  /** Asks the page about what it holds (the selection, the blocks to look for names in, where a fix would land). */
  ask<K extends Question['kind']>(question: Extract<Question, { kind: K }>): Promise<Extract<Answer, { kind: K }>>;
}

/** The text the page shows. A screen makes one when it reads a text, and gives that same one until it reads again: what she typed
 * since is in the page and nowhere else. */
export interface Shown {
  /** Whose text it is: new blocks of the same one are followed, keeping the caret, and another's are loaded. */
  readonly key: string;
  readonly blocks: readonly Block[];
  /** Whether the blocks were read as verse. */
  readonly verse: boolean;
  /** What the engine holds, when the blocks are hers and no file has them yet. */
  readonly over?: readonly Block[];
}

/** What the page says of her text. */
export interface Held {
  readonly edits: BlockEdit[];
  readonly typed: number;
  readonly review: CommentEditState;
  /** The text it is of: the page may still have the one before the last it was given. */
  readonly shown: Shown | null;
}

interface Props {
  readonly shown: Shown | null;
  /** What the text is to its work; nothing for a document, whose blocks are not marked. */
  readonly part?: PartOfWork | undefined;
  /** She held a block of a part. */
  readonly onBlockMenu?: (block: HeldBlock) => void;
  readonly scheme: Scheme;
  readonly backgroundColor: string;
  readonly onLoaded?: (blocks: number) => void;
  /** Whether the text can be typed in: a locked part is read, not edited. */
  readonly editable?: boolean;
  /** The author changed the text (at every change, before she pauses). */
  readonly onEdit?: (typed: number) => void;
  /** The author changed the text and paused: the blocks, as the desktop sends them to its save. */
  readonly onEdits?: (held: Held) => void;
  readonly onFocus?: (focused: boolean) => void;
  /** The author pressed the leaf of a comment. */
  readonly onLeaf?: (id: string) => void;
  /** The text moved, or was loaded (`whole`): the spelling marks may be out of date. */
  readonly onSpellEdited?: (whole: boolean) => void;
  /** The author pressed a marked word. */
  readonly onSpellMenu?: (target: SpellingTarget) => void;
  /** Words are selected in the text, or no longer. */
  readonly onSelected?: (words: boolean) => void;
  /** The page's process was ended and its text is gone: the screen gives the page its text again. */
  readonly onLost?: () => void;
  readonly testID?: string;
  /** The two versions of each passage to draw in the text, or none. */
  readonly versions?: Versions | null;
  /** What she pressed under them, or that the text does not hold what they say. */
  readonly onVersion?: (choice: VersionChoice | 'refused') => void;
}

/** The boxes of a question and their words, as the page takes them. */
export type Versions = Omit<Extract<ToEditor, { type: 'versions' }>, 'type'>;

export interface PartOfWork {
  readonly textOnly: boolean;
  readonly dash: boolean;
}

/** Something asked of the page, waiting for its answer. */
interface Waiting<T> {
  readonly resolve: (value: T) => void;
  readonly reject: (error: Error) => void;
}

export const EditorView = forwardRef<EditorHandle, Props>(function EditorView(props, ref) {
  const { shown, part, onBlockMenu, scheme, backgroundColor, onLoaded, onEdit, onEdits, onFocus, onLeaf, onSpellEdited, onSpellMenu, onSelected, onLost, editable = true, testID, versions = null, onVersion } = props;
  const web = useRef<WebView<object>>(null);
  const ready = useRef(false);
  const queue = useRef<ToEditor[]>([]);
  const requests = useRef(new Map<number, Waiting<Held>>());
  const questions = useRef(new Map<number, Waiting<Answer>>());
  const counter = useRef(0);
  const loads = useRef<Waiting<void>[]>([]);
  const { text } = useLook();
  const latest = useRef({ shown, scheme, text, part, versions });
  latest.current = { shown, scheme, text, part, versions };
  /** The last text the page was given, with its number. */
  const given = useRef<{ readonly text: number; readonly shown: Shown | null }>({ text: 0, shown: null });

  const send = useCallback((message: ToEditor) => {
    if (!ready.current) queue.current.push(message);
    else web.current?.injectJavaScript(scriptFor(message));
  }, []);
  const give = useCallback((next: Shown, as: 'load' | 'follow' = 'load'): ToEditor => {
    given.current = { text: given.current.text + 1, shown: next };
    const text = { text: given.current.text, blocks: [...next.blocks] };
    return as === 'follow' ? { type: 'follow', ...text } : { type: 'load', ...text, verse: next.verse, ...(next.over && { over: [...next.over] }) };
  }, []);

  useImperativeHandle(
    ref,
    () => ({
      send,
      load: (blocks, verse = false) =>
        new Promise<void>((resolve, reject) => {
          loads.current.push({ resolve, reject });
          send(give({ key: '', blocks, verse }));
        }),
      edits: () =>
        new Promise((resolve, reject) => {
          counter.current += 1;
          requests.current.set(counter.current, { resolve, reject });
          send({ type: 'request', request: counter.current });
        }),
      ask: (question) =>
        new Promise((resolve, reject) => {
          counter.current += 1;
          questions.current.set(counter.current, { resolve: resolve as (answer: Answer) => void, reject });
          send({ type: 'ask', request: counter.current, question });
        }),
    }),
    [send, give],
  );

  useEffect(() => send({ type: 'scheme', scheme }), [scheme, send]);
  useEffect(() => send({ type: 'text', text }), [text, send]);
  useEffect(() => send({ type: 'editable', editable }), [editable, send]);
  const isPart = part !== undefined;
  const textOnly = part?.textOnly ?? true;
  const dash = part?.dash ?? false;
  useEffect(() => send({ type: 'release', part: isPart, textOnly, dash }), [isPart, textOnly, dash, send]);
  useEffect(() => {
    if (!shown) return;
    const last = given.current.shown;
    send(give(shown, ready.current && last?.key === shown.key && last.verse === shown.verse ? 'follow' : 'load'));
  }, [shown, send, give]);
  // After the blocks: a text that changed takes the boxes away, and they are put back over it.
  const drawn = useRef(false);
  useEffect(() => {
    if (!versions && !drawn.current) return;
    drawn.current = versions !== null;
    send({ type: 'versions', ...(versions ?? { places: [], words: { pick: '', both: '', later: '' } }) });
  }, [versions, shown, send]);

  const onMessage = useCallback(
    (event: WebViewMessageEvent) => {
      const message: FromEditor | null = parseFromEditor(event.nativeEvent.data);
      if (!message) return;
      switch (message.type) {
        case 'ready': {
          ready.current = true;
          // What was asked before the page was there goes now, in order; the scheme first so the first paint is right.
          const first: ToEditor[] = [{ type: 'scheme', scheme: latest.current.scheme }, { type: 'text', text: latest.current.text }];
          if (latest.current.shown) first.push(give(latest.current.shown));
          const rest = queue.current.filter((m) => m.type !== 'scheme' && m.type !== 'text' && m.type !== 'load' && m.type !== 'follow' && m.type !== 'versions');
          queue.current = [];
          // The page says nothing of the work it was in before it was lost.
          if (latest.current.part) first.push({ type: 'release', part: true, ...latest.current.part });
          if (latest.current.versions) first.push({ type: 'versions', ...latest.current.versions });
          for (const m of [...first, ...rest]) web.current?.injectJavaScript(scriptFor(m));
          break;
        }
        case 'loaded':
          loads.current.shift()?.resolve();
          onLoaded?.(message.blocks);
          break;
        case 'edits': {
          const { request, edits, typed, review } = message;
          const said = { edits, typed, review, shown: message.text === given.current.text ? given.current.shown : null };
          if (request === null) onEdits?.(said);
          else {
            requests.current.get(request)?.resolve(said);
            requests.current.delete(request);
          }
          break;
        }
        case 'focus':
          onFocus?.(message.focused);
          break;
        case 'answer':
          questions.current.get(message.request)?.resolve(message.answer);
          questions.current.delete(message.request);
          break;
        case 'leaf':
          onLeaf?.(message.id);
          break;
        case 'blockMenu':
          onBlockMenu?.(message.block);
          break;
        case 'spellEdited':
          onSpellEdited?.(message.whole);
          break;
        case 'selected':
          onSelected?.(message.words);
          break;
        case 'spellMenu':
          onSpellMenu?.(message.target);
          break;
        case 'version':
          onVersion?.(message.choice);
          break;
        case 'error': {
          gaveUp('editor-page');
          const request = message.request ?? 0;
          const asked = requests.current.get(request) ?? questions.current.get(request);
          requests.current.delete(request);
          questions.current.delete(request);
          asked?.reject(new Error(message.message));
          break;
        }
        case 'edit':
          onEdit?.(message.typed);
          break;
      }
    },
    [give, onEdit, onEdits, onFocus, onLeaf, onBlockMenu, onSpellEdited, onSpellMenu, onSelected, onLoaded, onVersion],
  );

  /** The process is gone: nothing asked of it will be answered, and nothing waiting to be sent to it is about its next page. */
  const lost = useCallback(() => {
    ready.current = false;
    queue.current = [];
    const gone = new Error('the editor page was closed by the system');
    const waiting = [...requests.current.values(), ...questions.current.values(), ...loads.current];
    requests.current.clear();
    questions.current.clear();
    loads.current = [];
    for (const { reject } of waiting) reject(gone);
    onLost?.();
    web.current?.reload();
  }, [onLost]);

  return (
    <WebView<object>
      ref={web}
      testID={testID}
      source={{ html: EDITOR_HTML }}
      originWhitelist={['about:*']}
      onMessage={onMessage}
      // iOS ends a WebView's web process when memory runs short: the page comes back empty, so it is loaded again.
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
