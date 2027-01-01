// Notas (E99–E105 as they apply to touch): the list, and the note at its side on the iPad or pushed over it on the iPhone.
// A note is written where it is read and saves itself; nothing here keeps her words, which the notes store does.
import { router, useFocusEffect, useLocalSearchParams } from 'expo-router';
import { useCallback, useEffect, useRef, useState } from 'react';
import { Pressable, ScrollView, Text, View, useWindowDimensions } from 'react-native';
import type { NotebookEntry } from '@engine/bindings';
import { es } from '@ui/copy/es';
import { notes as copy } from '@ui/copy/notes';
import { draftRow, filtered, keptOrder, noteFilters, noteRow, type NoteFilter } from '@ui/rules/notebook/notes';
import { isDirty, wordsOf } from '@ui/rules/notebook/note-writing';

import { useLaunchStep } from '../../platform/launch-step';
import { useLate } from '../../platform/use-wait';
import type { NoteStore } from './note-store';
import { today } from '../../platform/clock';
import { notebook, notesCopy } from '../../copy/notebook-copy';
import { NotePane, openTalk } from './notes/note-pane';
import { NoteQuestion } from './notes/note-question';
import { NoteLine, type Line } from './notes/rows';
import { useTalkThere } from './notes/talk-there';
import { useNotes } from './notes/use-notes';
import { useSpace } from '../../space/space-context';
import { inEntries, useFoundEntry } from '../search/found';
import { SearchStrip } from '../search/strip';
import { NavBar, PhoneScreen } from '../../ui/phone';
import { WideBar } from '../../shell/bar';
import { Detail } from '../../ui/wide';
import { usePalette } from '../../theme/palette';
import { ActionMenu, type Action } from '../../ui/action-menu';
import { NoticeBar, useWide } from '../../ui/board';
import { Icon } from '../../ui/Icon';
import { useInsets } from '../../ui/insets';
import { Btn, Group, IconButton, prose } from '../../ui/kit';
import { NavTitle, Quiet } from '../../ui/page-parts';
import { SearchedPage } from '../search/searched-page';
import { DecisionsGaps } from '../../ui/skeletons';
import { HealthSheet, useHealth } from '../story/Health';
import { Filters, useNotebook } from './notebook-parts';

/** `.n-r`'s column on the iPad's board, narrower in a window held upright. */
const COLUMN = 452;

/** The lines of the list: the notes of the notebook, newest first, with the ones that have no file, yet or any more, on top. */
function linesOf(entries: readonly NotebookEntry[], store: NoteStore, work: string): Line[] {
  const day = today();
  const listed = new Set(entries.map((entry) => entry.id));
  const drafts = store
    .unsaved(work)
    .filter((note) => note.id === null || !listed.has(note.id))
    .map((note) => draftRow(note.key, note.title, note.held.flatMap(wordsOf), note.state === 'failed' || note.state === 'conflict'));
  const filed = entries.map((entry) => {
    const key = store.keyOf(work, entry.id);
    const held = store.note(work, key);
    const unsaved = held !== null && isDirty(held) && held.state !== 'rest';
    const row = noteRow(key, entry, day, unsaved);
    if (store.unreadable(work, key)) return { ...row, line: copy.unreadableRow, unreadable: true };
    return held?.title && isDirty(held) ? { ...row, title: held.title } : row;
  });
  return [...drafts, ...filed];
}

/** Opens the note the notice of what waits asks for, once its tree is the one she is in, as often as it asks. */
function useAsked(show: (id: string) => void, work: string): void {
  const { space } = useSpace();
  const asked = useLocalSearchParams<{ work?: string; note?: string; asked?: string }>();
  const done = useRef<string | undefined>(undefined);
  useEffect(() => {
    if (!asked.note || asked.work !== work || !space || done.current === asked.asked) return;
    done.current = asked.asked;
    show(asked.note);
  }, [asked.note, asked.asked, asked.work, work, space, show]);
}

/** The order stays while a note is open: a save does not move the line under her finger. */
function useKeptOrder(lines: readonly Line[], keeping: boolean): readonly Line[] {
  const order = useRef<readonly string[]>([]);
  const now = lines.map((line) => line.key);
  order.current = keeping ? keptOrder(now, order.current) : now;
  return order.current.flatMap((key) => lines.filter((line) => line.key === key));
}

/** The note that is open, and what it takes to open another: what she leaves is saved, and goes into a version. */
function useOpen(store: NoteStore, work: string, linked: string | undefined) {
  const { space } = useSpace();
  const [at, setAt] = useState<{ readonly work: string; readonly key: string } | null>(null);
  const latest = useRef(at);
  latest.current = at;
  const show = useCallback(
    (id: string | null) => {
      const next = id === null ? null : { work, key: store.keyOf(work, id) };
      const left = latest.current;
      if (next) store.open(work, next.key);
      latest.current = next;
      setAt(next);
      if (!left || (left.work === next?.work && left.key === next.key)) return;
      const wrote = store.writes;
      store.leave(left.work, left.key);
      if (store.writes !== wrote) space?.recordVersion();
    },
    [store, work, space],
  );
  // The page stays while she goes to another work: the note of the one before is left, as when she closes it.
  const strange = at !== null && work !== '' && at.work !== work;
  useEffect(() => {
    if (strange) show(null);
  }, [strange, show]);
  // A link may name the note that is open. It is followed once: the page keeps it after she has gone on.
  const followed = useRef<string | null>(null);
  useEffect(() => {
    if (!linked || !work || !space || followed.current === linked) return;
    followed.current = linked;
    show(linked);
  }, [linked, work, space, show]);
  useAsked(show, work);
  useFocusEffect(useCallback(() => () => void store.flushAll(), [store]));
  return { open: at?.work === work ? at.key : null, show };
}

function Head({ hint }: { hint: boolean }) {
  const p = usePalette();
  if (!hint) return null;
  return <Text style={{ marginBottom: 12, paddingHorizontal: 4, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{copy.hint}</Text>;
}

/** «Todavía no hay notas»; on the phone with its button, on the iPad where the note would be. */
function Empty({ onWrite }: { onWrite?: () => void }) {
  const p = usePalette();
  const wide = useWide();
  return (
    <View testID="notes-empty" style={{ maxWidth: 300, paddingHorizontal: wide ? 0 : 24, paddingTop: wide ? 0 : 150, gap: 8, alignItems: 'flex-start' }}>
      <Icon name="file-text" size={24} color={p.ink3} />
      <Text accessibilityRole="header" style={{ marginTop: 4, fontSize: wide ? 15 : 19, fontWeight: '600', color: p.ink }}>{copy.emptyTitle}</Text>
      <Text style={{ fontSize: wide ? 14 : 16, lineHeight: wide ? 22 : 23, color: p.ink2 }}>{copy.emptyBody}</Text>
      {onWrite ? <Btn variant="secondary" label={notesCopy.writeOne} onPress={onWrite} testID="notes-empty-write" style={{ marginTop: 10 }} /> : null}
    </View>
  );
}

/** «No se ha podido abrir esta nota», to be read again, with the way to Salud. */
function Unreadable({ onRetry }: { onRetry: () => void }) {
  const p = usePalette();
  const health = useHealth();
  const [open, setOpen] = useState(false);
  return (
    <View testID="note-unreadable" style={{ padding: 24, gap: 12, alignItems: 'flex-start' }}>
      <Text style={{ fontSize: 16, lineHeight: 23, color: p.ink2 }}>{copy.unreadable}</Text>
      <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 8 }}>
        <Btn small variant="secondary" label={copy.retry} onPress={onRetry} testID="note-reread" />
        <Btn small variant="secondary" label={copy.health} onPress={() => setOpen(true)} testID="note-health" />
      </View>
      <HealthSheet visible={open} onClose={() => setOpen(false)} health={health} />
    </View>
  );
}

export function LooseNotes() {
  const notebookPage = useNotebook();
  const { read, work: current, view } = notebookPage;
  const work = current?.id ?? '';
  const store = useNotes(current?.id ?? null);
  const { reading, space } = useSpace();
  const wide = useWide();
  const linked = useLocalSearchParams<{ entry?: string }>().entry;
  const { open, show } = useOpen(store, work, linked);
  const [filter, setFilter] = useState<NoteFilter>('all');
  const [asked, setAsked] = useState<{ key: string; failed: boolean } | null>(null);
  const [menu, setMenu] = useState(false);
  useFoundEntry('note', show);

  // What was written to the folder is read again into the list.
  const { reload } = read;
  const writes = store.writes;
  useEffect(() => {
    if (writes) reload();
  }, [writes, reload]);

  const entries = notebookPage.entries('note');
  const all = useKeptOrder(linesOf(entries, store, work), open !== null);
  const filters = noteFilters(all);
  const lines = filtered(all, filters.length ? filter : 'all');
  const loaded = read.value !== null;
  const late = useLate(!loaded && !read.failed, 200);

  // The iPad always has one beside the list: the first, until she opens another.
  const first = wide && loaded ? (lines[0]?.key ?? null) : null;
  useEffect(() => {
    if (wide && open === null && first !== null) show(first);
  }, [wide, open, first, show]);

  const note = open === null ? null : store.note(work, open);
  const talk = useTalkThere(work, note?.conversation ?? null);
  const unreadable = open !== null && store.unreadable(work, open);
  const write = () => show(store.begin(work));
  const entryOf = (key: string) => entries.find((entry) => store.keyOf(work, entry.id) === key) ?? null;
  const titleOf = (key: string) => store.note(work, key)?.title || all.find((line) => line.key === key)?.title || copy.untitled;
  const talked = (key: string) => (store.note(work, key)?.conversation ?? entryOf(key)?.conversation) !== undefined && (store.note(work, key)?.conversation ?? entryOf(key)?.conversation) !== null;

  const confirm = () => {
    if (!asked) return;
    const at = lines.findIndex((line) => line.key === asked.key);
    const next = lines[at + 1]?.key ?? lines[at - 1]?.key ?? null;
    if (!store.remove(work, asked.key, entryOf(asked.key))) return setAsked({ ...asked, failed: true });
    setAsked(null);
    if (open === asked.key) show(wide ? next : null);
    space?.recordVersion();
    reload();
    notebookPage.say({ text: copy.removed, done: true });
  };

  const goTalk = talk ? () => (store.flush(work, open ?? ''), openTalk(work, talk, reading?.resumes[work], view?.nodes ?? [])) : null;
  const remove = (key: string) => setAsked({ key, failed: false });
  const question = asked ? <NoteQuestion title={titleOf(asked.key)} talk={talked(asked.key)} failed={asked.failed} onKept={() => setAsked(null)} onConfirmed={confirm} /> : null;
  const notice = <NoticeBar notice={notebookPage.notice} onDone={notebookPage.hush} />;
  const empty = loaded && all.length === 0;

  const target = open ?? lines[0]?.key ?? null;
  useLaunchStep('new', write, loaded);
  useLaunchStep('note-menu', () => setMenu(true), open !== null);
  useLaunchStep('quit', () => target && remove(target), loaded);
  useLaunchStep('remove', confirm, asked !== null);
  useLaunchStep('filter', (value) => setFilter(value as NoteFilter), loaded);
  const rows = lines.map((line, at) => (
    <NoteLine key={line.key} line={line} first={at === 0} current={wide && line.key === open} grouped={!wide} onOpen={() => show(line.key)} onRemove={() => remove(line.key)} />
  ));
  const chips = filters.length ? <Filters options={filters.map((one) => ({ value: one.filter, label: one.label }))} value={filter} onChange={setFilter} label={copy.filtersLabel} /> : null;
  const loading = read.failed ? <Quiet>{notebook.failed}</Quiet> : late ? <View accessible accessibilityLabel={copy.loading}><DecisionsGaps /></View> : null;
  const pane = open !== null && unreadable ? <Unreadable onRetry={() => store.open(work, open)} /> : note ? <NotePane key={note.key} note={note} store={store} talk={talk} actions={wide ? <PadActions onTalk={goTalk} onRemove={note.id === null && !note.changes ? null : () => remove(note.key)} /> : null} /> : null;

  if (wide) {
    return (
      <PadNotes question={question} notice={notice} pane={pane ?? (empty ? <View style={{ flex: 1, alignItems: 'center', justifyContent: 'center' }}><Empty /></View> : null)} onWrite={write}>
        {chips}
        {loaded ? rows : loading}
      </PadNotes>
    );
  }
  if (open !== null) return <PhoneNote pane={pane} question={question} onBack={() => show(null)} menu={menu} setMenu={setMenu} onTalk={goTalk} onRemove={note && (note.id !== null || note.changes > 0) ? () => remove(note.key) : null} />;
  return (
    <SearchedPage testID="notes" searched={inEntries('note')} title={copy.title} back={{ label: notebook.back, onPress: () => router.navigate('/cuaderno') }} actions={[{ label: copy.newNote, icon: 'plus', onPress: write, testID: 'write-note' }]} max={680} over={<>{notice}{question}</>}>
      {empty ? <Empty onWrite={write} /> : null}
      <Head hint={!empty} />
      {loaded ? chips : null}
      {loaded && lines.length ? <Group>{rows}</Group> : null}
      {loaded ? null : loading}
    </SearchedPage>
  );
}

/** «Abrir la conversación» and «Quitar», in sight beside the note's line, as on the Mac. */
function PadActions({ onTalk, onRemove }: { onTalk: (() => void) | null; onRemove: (() => void) | null }) {
  const p = usePalette();
  const button = (label: string, onPress: () => void, testID: string) => (
    <Pressable key={testID} testID={testID} accessibilityRole="button" accessibilityLabel={label} onPress={onPress} style={{ minHeight: 44, justifyContent: 'center', paddingHorizontal: 12 }}>
      <Text style={{ fontSize: 13, fontWeight: '600', color: p.ink2 }}>{label}</Text>
    </Pressable>
  );
  return (
    <>
      {onTalk ? button(copy.openTalk, onTalk, 'note-open-talk') : null}
      {onRemove ? button(copy.remove, onRemove, 'note-quit') : null}
    </>
  );
}

function PadNotes({ children, pane, question, notice, onWrite }: { children: React.ReactNode; pane: React.ReactNode; question: React.ReactNode; notice: React.ReactNode; onWrite: () => void }) {
  const p = usePalette();
  const { width } = useWindowDimensions();
  return (
    <Detail tone="paper" testID="notes">
      <WideBar title={copy.title} />
      <SearchStrip here={inEntries('note')} />
      <View style={{ flex: 1, flexDirection: 'row' }}>
        <ScrollView style={{ flexGrow: 0, width: Math.min(COLUMN, Math.round(width * 0.4)), borderRightWidth: 1, borderRightColor: p.line }} keyboardShouldPersistTaps="handled" contentContainerStyle={{ paddingHorizontal: 14, paddingTop: 18, paddingBottom: 24 }}>
          <Text accessibilityRole="header" style={[prose(true, 32), { paddingHorizontal: 14, fontSize: 32, lineHeight: 40, color: p.ink }]}>{copy.title}</Text>
          <Text style={{ marginTop: 6, marginBottom: 18, paddingHorizontal: 14, fontSize: 14, lineHeight: 20, color: p.ink2 }}>{copy.hint}</Text>
          <Pressable testID="write-note" accessibilityRole="button" accessibilityLabel={copy.write} onPress={onWrite} style={{ minHeight: 44, flexDirection: 'row', alignItems: 'center', gap: 10, marginHorizontal: 14, marginBottom: 14, paddingHorizontal: 16, borderRadius: 12, borderWidth: 1, borderColor: p.line, backgroundColor: p.raised }}>
            <Icon name="plus" size={16} color={p.moss} />
            <Text style={{ fontSize: 15, color: p.ink3 }}>{copy.write}</Text>
          </Pressable>
          {children}
        </ScrollView>
        <View style={{ flex: 1, minWidth: 0 }}>{pane}</View>
      </View>
      {notice}
      {question}
    </Detail>
  );
}

/** A note pushed over the list on the phone, with what can be done to it behind ⋯. */
function PhoneNote({ pane, question, onBack, menu, setMenu, onTalk, onRemove }: { pane: React.ReactNode; question: React.ReactNode; onBack: () => void; menu: boolean; setMenu: (open: boolean) => void; onTalk: (() => void) | null; onRemove: (() => void) | null }) {
  const { width } = useWindowDimensions();
  const insets = useInsets();
  const actions: Action[] = [
    ...(onTalk ? [{ label: copy.openTalk, icon: 'messages-square', onPress: onTalk, testID: 'note-open-talk' }] : []),
    ...(onRemove ? [{ label: `${copy.remove}…`, icon: 'trash-2', danger: true, onPress: onRemove, testID: 'note-quit' }] : []),
  ];
  return (
    <PhoneScreen testID="note-page" paper>
      <NavBar back={{ label: copy.title, onPress: onBack }} title={<NavTitle>{''}</NavTitle>} actions={actions.length ? <IconButton name="ellipsis" label={es.voice.more} onPress={() => setMenu(true)} testID="note-more" /> : null} />
      {pane}
      {menu ? <ActionMenu at={{ x: width - 12, y: insets.top + 26 }} actions={actions} onClose={() => setMenu(false)} testID="note-menu" /> : null}
      {question}
    </PhoneScreen>
  );
}
