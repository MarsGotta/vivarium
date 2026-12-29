// The free text of a root (P6): read on the page, written in the editor the notes use, saved by the engine's own save. What
// is written is held on the device until its file has it, and waits beside the question when the file moved on.
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { Animated, AppState, Pressable, Text, View } from 'react-native';
import type { Block, RootView, SearchResult } from '@engine/bindings';
import { es } from '@ui/copy/es';
import { notes } from '@ui/copy/notes';

import type { FromEditor } from '../../editor-web/protocol';
import { NoteWeb, type NoteWebHandle } from '../editor/NoteWeb';
import { dropText, heldText, holdText, type TextPlace } from '../lib/held-root-text';
import { useLaunchStep } from '../lib/launch-step';
import { useLook } from '../lib/look-context';
import { useEngine } from '../lib/use-fresh';
import { review as words } from '../model/copy';
import { attempt } from '../model/roots-reads';
import { NoteBar, type NoteTool } from '../notes/note-bar';
import { useKeyboard } from '../screens/write-parts';
import { Found } from '../search/found';
import { usePalette, useScheme } from '../theme/palette';
import { useInsets } from '../ui/insets';
import { Btn, Card, IconButton, faceOf } from '../ui/kit';
import { AppModal } from '../ui/modal';
import type { PagesSpace } from './bridge';
import { saveHeldText, type TextSaved } from './save-text';
import { usePagesSpace, type OpenRoot } from './use-root';

const TOOLS: readonly NoteTool[] = ['bold', 'italic', 'list'];

function wordsOfBlock(block: Block): string {
  if (block.kind === 'paragraph') return block.runs.map((run) => run.text).join('');
  if (block.kind === 'rich') return 'runs' in block.node ? block.node.runs.map((run) => run.text).join('') : '';
  return block.text;
}

const readView = (space: PagesSpace, place: TextPlace): RootView => JSON.parse(space.root(place.work, place.root)) as RootView;

/** The text of the root as she has it: what her file says, or what waits to go into it. */
function useRootText(open: OpenRoot) {
  const space = usePagesSpace();
  const [state, setState] = useState<{ saved: TextSaved; writing: number }>({ saved: 'saved', writing: 0 });
  const { work, root, session } = open;
  const place = useMemo<TextPlace>(() => ({ space: space?.linkedSpace?.() ?? null, work, root }), [space, work, root]);
  const view = useEngine(() => (space ? attempt(() => readView(space, place)) : null), [space, place, open.state.data.revision, state]);
  const held = heldText(place);
  const save = useCallback(() => {
    if (!space) return 'failed';
    const saved = saveHeldText(space, place);
    setState((was) => ({ ...was, saved }));
    if (saved === 'saved') session.refresh();
    return saved;
  }, [space, place, session]);
  // What was left unwritten, by closing the app or by a file that would not take it, is tried as the page is opened.
  useEffect(() => void (heldText(place) && save()), [place, save]);
  const discard = () => {
    dropText(place);
    setState((was) => ({ saved: 'saved', writing: was.writing }));
  };
  const reload = () => setState((was) => ({ ...was, writing: was.writing + 1 }));
  return { space, place, view, held, save, discard, reload, saved: state.saved, writing: state.writing };
}

type RootText = ReturnType<typeof useRootText>;

/** What the page of the editor is given: the blocks of the file and the ones to show, with no title. */
function shown(space: PagesSpace, place: TextPlace, hint: string) {
  const held = heldText(place);
  const view = held ? null : readView(space, place);
  const base = held?.base ?? view?.blocks ?? [];
  return {
    title: '',
    bare: true,
    places: [{ speaker: null, mine: false, proposal: false, first: 0, base, held: held?.blocks ?? base }],
    labels: { title: '', text: es.roots.prose, placeholder: hint, question: '', answer: '' },
    startTitle: false,
  };
}

/** Holds each change on the device, numbered against the file as it was when she started. */
function useHolding(text: RootText) {
  const read = useRef<{ revision: string; base: readonly Block[] } | null>(null);
  const start = () => {
    const held = heldText(text.place);
    const view = held ? null : attempt(() => readView(text.space!, text.place));
    read.current = held ? { revision: held.revision, base: held.base } : view ? { revision: view.revision, base: view.blocks } : null;
  };
  const typed = (edits: Extract<FromEditor, { type: 'noteEdit' }>['edits'], blocks: readonly Block[]) => {
    if (read.current) holdText({ ...text.place, ...read.current, blocks, edits });
  };
  return { start, typed };
}

function Writing({ open, text, hint, onClose }: { open: OpenRoot; text: RootText; hint: string; onClose: () => void }) {
  const p = usePalette();
  const scheme = useScheme();
  const insets = useInsets();
  const keyboard = useKeyboard();
  const web = useRef<NoteWebHandle>(null);
  const [marks, setMarks] = useState<Extract<FromEditor, { type: 'marks' }>>({ type: 'marks', bold: false, italic: false, list: false, words: false });
  const holding = useHolding(text);
  const { save, reload } = text;
  // On the way out of the app what she has goes to the file; the editor then reads the file again, as its blocks are numbered anew.
  useEffect(() => {
    const app = AppState.addEventListener('change', (next) => {
      if (next !== 'active' && heldText(text.place) && save() === 'saved') reload();
    });
    return () => app.remove();
  });
  const failed = text.saved === 'failed' ? { text: es.roots.saveFailed, retry: notes.retry } : null;
  return (
    <AppModal visible animationType="slide" onRequestClose={onClose}>
      <Animated.View testID="root-writing" style={{ flex: 1, backgroundColor: p.paper, paddingTop: insets.top, paddingBottom: keyboard.height }}>
        <View style={{ flexDirection: 'row', alignItems: 'center', minHeight: 50, paddingHorizontal: 8 }}>
          <IconButton name="chevron-left" label={words.close} onPress={onClose} testID="root-writing-close" />
          <Text accessibilityRole="header" numberOfLines={1} style={{ flex: 1, paddingLeft: 6, fontSize: 17, fontWeight: '600', color: p.ink }}>{open.name}</Text>
        </View>
        <View style={{ flex: 1, width: '100%', maxWidth: 632, alignSelf: 'center', paddingHorizontal: 4 }}>
          <NoteWeb
            ref={web}
            doc={`${open.work}/${open.root}/${text.writing}`}
            note={() => (holding.start(), shown(text.space!, text.place, hint))}
            failure={failed}
            found={null}
            scheme={scheme}
            backgroundColor={p.paper}
            onTitle={() => undefined}
            onPlace={(_, edits, blocks) => holding.typed(edits, blocks)}
            onMarks={setMarks}
            onFocus={() => undefined}
            onRetry={() => void save()}
          />
        </View>
        <NoteBar keyboard={keyboard.shown} marks={marks} only={TOOLS} onTool={(tool) => web.current?.send({ type: tool as 'bold' | 'italic' | 'list' })} />
      </Animated.View>
    </AppModal>
  );
}

/** Her words are not in the file: why, and the way to let them go. */
function Waiting({ text }: { text: RootText }) {
  const p = usePalette();
  if (text.saved === 'saved') return null;
  return (
    <Card ring testID="root-text-issue">
      <Text accessibilityRole="alert" style={{ fontSize: 15, lineHeight: 20, color: p.ink }}>{text.saved === 'held' ? es.roots.conflict : es.roots.saveFailed}</Text>
      <Btn small variant="secondary" label={es.roots.discard} onPress={text.discard} testID="discard-text" style={{ marginTop: 10, alignSelf: 'flex-start' }} />
    </Card>
  );
}

export function Prose({ open }: { open: OpenRoot }) {
  const p = usePalette();
  const text = useRootText(open);
  const [writing, setWriting] = useState(false);
  useLaunchStep('root-text', () => setWriting(true), Boolean(text.view));
  const view = text.view;
  if (!view || view.unreadable !== null) return null;
  const hint = open.catalogue.types.find((type) => type.id === view.summary.typeId)?.proseHint ?? es.editor.placeholder;
  // The page reads as the editor writes: the letter and the size of Ajustes.
  const { text: look } = useLook();
  const drawn = [faceOf(look.font), { fontSize: look.size, lineHeight: Math.round((look.size * 5) / 3) }];
  const paragraphs = (text.held?.blocks ?? view.blocks).map(wordsOfBlock).filter(Boolean);
  const here = (result: SearchResult) => result.place.area === 'roots' && result.place.rootId === open.root;
  const close = () => {
    text.save();
    setWriting(false);
  };
  return (
    <View style={{ marginTop: 14, marginHorizontal: 4, gap: 10 }}>
      <Waiting text={text} />
      <Pressable testID="root-prose" accessibilityRole="button" accessibilityHint={es.roots.prose} onPress={() => setWriting(true)} style={{ minHeight: 44, gap: 10 }}>
        {paragraphs.map((paragraph, index) => (
          <Text key={index} style={[...drawn, { color: p.ink }]}>
            <Found text={paragraph} here={here} />
          </Text>
        ))}
        {paragraphs.length ? null : <Text style={[...drawn, { color: p.ink3 }]}>{hint}</Text>}
      </Pressable>
      {writing ? <Writing open={open} text={text} hint={hint} onClose={close} /> : null}
    </View>
  );
}
