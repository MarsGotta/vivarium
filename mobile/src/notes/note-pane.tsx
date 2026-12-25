// A note where it is read and written (iPhoneNota, iPhoneNotaConversacion, iPhoneNotaNueva, and the right of iPadNotas): the
// line that says its day and whether it is saved, the page with its title and words, and the bar on the keyboard. No edit mode
// and no button to save.
import { router } from 'expo-router';
import { useRef, useState, type ReactNode } from 'react';
import { Animated, Text, View } from 'react-native';
import type { Conversation, RootCatalogue } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';
import { notes as copy } from '@ui/copy/notes';
import { noteDay } from '@ui/rules/notes';
import { outsideBody, outsideTitle } from '@ui/rules/phrases';
import { saysNothingYet, type OpenNote } from '@ui/state/note-writing';

import type { FromEditor } from '../../editor-web/protocol';
import { NoteWeb, type NoteWebHandle } from '../editor/NoteWeb';
import { useLaunchStep } from '../lib/launch-step';
import { useSpace } from '../lib/space-context';
import type { NoteStore } from '../lib/note-store';
import { useWork } from '../lib/use-work';
import { nowSeconds, today } from '../model/clock';
import { review as words } from '../model/copy';
import type { InsertId } from '../../../ui/src/rules/insert';
import { rootChatPart } from '../model/entries';
import { Addition, AdditionLine } from '../review/addition';
import { PhoneSheet } from '../review/frame';
import { InsertBody, InsertCard } from '../review/insert';
import { useAddition } from '../review/use-addition';
import type { ReviewPorts } from '../review/use-review';
import { openRoot } from '../screens/Roots';
import { useKeyboard } from '../screens/write-parts';
import { markFor } from '../search/open';
import { useTrip } from '../lib/search-context';
import { SearchStrip } from '../search/strip';
import { usePalette, useScheme } from '../theme/palette';
import { useWide } from '../ui/board';
import { AppModal } from '../ui/modal';
import { Btn, Card } from '../ui/kit';
import { NoteBar, type NoteTool } from './note-bar';

/** «14 dic · Guardado», «Conversación guardada el 12 dic · Sin guardar», «Nota nueva». */
export function headLine(note: OpenNote): string {
  if (note.id === null && saysNothingYet(note)) return copy.newNote;
  const state = note.state === 'failed' || note.state === 'conflict' ? copy.unsaved : copy.saved;
  if (note.voices.some((voice) => voice.speaker !== null)) return `${fill(copy.talkSaved, { date: noteDay(note.date, '') })} · ${state}`;
  const day = today();
  return `${noteDay(note.edited ?? note.date ?? day, day, copy.todayHead)} · ${state}`;
}

/** What the page is given to draw the note as the store holds it. */
function shown(note: OpenNote) {
  return {
    title: note.title,
    places: note.voices.map((voice, at) => ({ ...voice, base: note.base[at] ?? [], held: note.held[at] ?? [] })),
    labels: { title: copy.titleField, text: copy.textField, placeholder: copy.placeholder, question: copy.question, answer: copy.answer },
    startTitle: note.id === null && saysNothingYet(note),
  };
}

/** The question of the documents, for a note another program changed while she had words of hers not written yet. */
function Outside({ note, store }: { note: OpenNote; store: NoteStore }) {
  const p = usePalette();
  return (
    <Card wash testID="note-outside" style={{ marginHorizontal: 16, marginBottom: 10 }}>
      <Text accessibilityRole="header" style={{ fontSize: 16, lineHeight: 21, fontWeight: '600', color: p.ink }}>{outsideTitle(fill(copy.noteName, { title: note.title || copy.untitled }))}</Text>
      <Text style={{ marginTop: 4, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{outsideBody({ gender: 'feminine' }, nowSeconds())}</Text>
      <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 8, marginTop: 12 }}>
        <Btn small label={es.outside.keepMine} onPress={() => store.keep(note.work, note.key)} testID="keep-mine" />
        <Btn small variant="secondary" label={es.outside.followOutside} onPress={() => store.follow(note.work, note.key)} testID="follow-outside" />
      </View>
    </Card>
  );
}

/** «Añadir a una raíz» over the words she has selected, born with the note as its source. */
function useNoteRoots(note: OpenNote, store: NoteStore) {
  const { space, reload } = useSpace();
  const [catalogue, setCatalogue] = useState<RootCatalogue | null>(null);
  const latest = useRef(note);
  latest.current = note;
  const saver = useRef({
    flush: async () => void store.flush(latest.current.work, latest.current.key),
    get state() {
      return store.note(latest.current.work, latest.current.key)?.state === 'rest' ? 'saved' : 'unsaved';
    },
  });
  const ports = { space, work: note.work, part: note.id ?? '', editor: { current: null }, saver, reread: () => undefined } as unknown as ReviewPorts;
  const ctl = useAddition(ports, (rootId) => openRoot(note.work, rootId), reload, () => undefined);
  const open = (selected: string, create: string | null = null) => {
    try {
      setCatalogue(space ? (JSON.parse(space.roots(note.work)) as RootCatalogue) : null);
    } catch {
      setCatalogue(null);
    }
    const now = store.note(note.work, note.key) ?? note;
    if (!store.flush(note.work, note.key) || !now.id) return;
    void ctl.open(selected, create, now.title || null);
  };
  return { ctl, catalogue, open };
}

/** «Insertar», the part's own menu without what a note has nowhere to take. */
function Insert({ open, wide, onClose, onBlock }: { open: boolean; wide: boolean; onClose: () => void; onBlock: (id: string, name: string) => void }) {
  const { view } = useWork();
  if (!open) return null;
  const at = { group: view?.insert?.group ?? null, leaf: null, scenes: false, draft: false, connected: false, note: true };
  const body = <InsertBody at={at} wide={wide} parts={[]} onBlock={onBlock} onPart={() => undefined} />;
  if (!wide) return <PhoneSheet visible onClose={onClose} title={words.insert.title} testID="panel-insert">{body}</PhoneSheet>;
  return (
    <AppModal visible transparent animationType="fade" onRequestClose={onClose}>
      <InsertCard onClose={onClose}>{body}</InsertCard>
    </AppModal>
  );
}

export function NotePane({ note, store, talk, actions }: { note: OpenNote; store: NoteStore; /** The conversation it was kept from, while the chat has it. */ talk: Conversation | null; /** The iPad's «Abrir la conversación» and «Quitar», in sight at the right of the line. */ actions?: ReactNode }) {
  const p = usePalette();
  const wide = useWide();
  const scheme = useScheme();
  const web = useRef<NoteWebHandle>(null);
  const keyboard = useKeyboard();
  const [marks, setMarks] = useState<Extract<FromEditor, { type: 'marks' }>>({ type: 'marks', bold: false, italic: false, list: false, words: false });
  const [inserting, setInserting] = useState(false);
  const roots = useNoteRoots(note, store);
  const here = (result: { place: { area: string; entryId?: string } }) => result.place.area === 'notebook' && result.place.entryId === note.id;
  const trip = useTrip(here);
  const found = useRef<{ trip: unknown; mark: ReturnType<typeof markFor> | null }>({ trip: null, mark: null });
  if (found.current.trip !== trip) found.current = { trip, mark: trip ? markFor(trip) : null };

  const addSelection = async () => {
    const selected = await web.current?.selectedWords();
    if (selected) roots.open(selected);
  };
  const tool = (id: NoteTool) => {
    if (id === 'insert') return setInserting(true);
    // iOS gives an app no call to start dictation: the text takes the caret and the keyboard, whose own microphone dictates.
    web.current?.send({ type: id === 'dictate' ? 'focusCaret' : id });
  };
  const block = (id: string, name: string) => {
    setInserting(false);
    if (id === 'dictate') return tool('dictate');
    if (id === 'root' || id === 'createRoot') return roots.open('', id === 'createRoot' ? name : '');
    if (id !== 'leave' && !id.startsWith('pick:')) web.current?.send({ type: 'block', id: id as InsertId });
  };

  useLaunchStep('keyboard', () => tool('dictate'));
  useLaunchStep('select', (range) => {
    const [index = 0, from = 0, to = 0] = range.split(',').map(Number);
    web.current?.send({ type: 'selectText', index, from, to });
  });
  useLaunchStep('insert', () => setInserting(true));
  useLaunchStep('type', (text) => web.current?.send({ type: 'insert', text }));
  useLaunchStep('fail', () => store.refuse());
  useLaunchStep('outside', () => store.outside(note.work, note.key));

  return (
    <Animated.View testID="note-pane" style={{ flex: 1, backgroundColor: p.paper, paddingBottom: keyboard.height }}>
      <SearchStrip here={here} />
      <View style={{ flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', gap: 4, minHeight: wide ? 52 : 30, paddingLeft: wide ? 32 : 20, paddingRight: wide ? 14 : 20 }}>
        <Text testID="note-head" accessibilityLiveRegion="polite" style={{ flex: 1, minWidth: 140, fontSize: wide ? 13 : 14, color: p.ink3 }}>{headLine(note)}</Text>
        {actions}
      </View>
      {note.state === 'conflict' ? <Outside note={note} store={store} /> : null}
      <View style={{ flex: 1, width: '100%', maxWidth: wide ? 632 : undefined, alignSelf: 'center', paddingHorizontal: wide ? 20 : 4, paddingTop: wide ? 24 : 2 }}>
        <NoteWeb
          ref={web}
          doc={`${note.work}/${note.key}/${note.loads}`}
          note={() => shown(store.note(note.work, note.key) ?? note)}
          failure={note.state === 'failed' ? { text: copy.failed, retry: copy.retry } : null}
          found={found.current.mark}
          scheme={scheme}
          backgroundColor={p.paper}
          onTitle={(title) => store.titled(note.work, note.key, title)}
          onPlace={(at, edits, held) => store.typed(note.work, note.key, at, edits, held)}
          onMarks={setMarks}
          onFocus={(focused) => !focused && setMarks((was) => ({ ...was, words: false }))}
          onRetry={() => store.flush(note.work, note.key)}
        />
      </View>
      <AdditionLine ctl={roots.ctl} selected={marks.words && !inserting} onAdd={() => void addSelection()} />
      {/* The iPad's boards draw a note with no bar: there it comes with the keyboard it sits on. */}
      {wide && !keyboard.shown ? null : <NoteBar keyboard={keyboard.shown} marks={marks} onTool={tool} />}
      <Insert open={inserting} wide={wide} onClose={() => setInserting(false)} onBlock={block} />
      <Addition ctl={roots.ctl} catalogue={roots.catalogue} wide={wide} gender="feminine" />
    </Animated.View>
  );
}

/** Opens the chat on the conversation a note was kept from, over the part it was about. */
export function openTalk(work: string, talk: Conversation, resume: Parameters<typeof rootChatPart>[0], nodes: readonly { id: string; label: string; container: boolean }[]): void {
  const asked = [...talk.turns].reverse().find((turn) => turn.branch)?.branch?.id;
  const part = nodes.find((node) => node.id === asked && !node.container) ?? nodes.find((node) => node.id === rootChatPart(resume)) ?? nodes.find((node) => !node.container);
  if (part) router.navigate({ pathname: '/escribir', params: { work, part: part.id, title: part.label, conversation: talk.id } });
}
