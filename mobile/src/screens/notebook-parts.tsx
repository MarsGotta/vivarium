// What Decisiones and Revisiones share (P16): reading the notebook, doing something to an entry over the revision the page read,
// with its «Deshacer», the list and its filters, the detail a press brings out, and the field where something is written in place.
import { useState, type ReactNode } from 'react';
import { Pressable, ScrollView, Text, TextInput, View } from 'react-native';
import { es } from '@ui/copy/es';
import type { MarkedEntry, Notebook, NotebookEntry, RetiredPlace } from '@engine/bindings';

import { ask, type Answered, type Outcome } from '../lib/board';
import { touched } from '../model/copy';
import { useRead } from '../lib/use-read';
import { useWork } from '../lib/use-work';
import { SidePanel } from '../review/frame';
import { usePalette } from '../theme/palette';
import { PROSE_FONT_MEDIUM } from '../theme/vivarium-theme';
import { BoardDetail, useNotice, useWide } from '../ui/board';
import { Btn, Group, IconButton, prose } from '../ui/kit';

export function useNotebook() {
  const { space, work, view } = useWork();
  const last = useRead<{ of: string; book: Notebook; retired: RetiredPlace[] }>(
    space && work ? () => ({ of: work.id, book: JSON.parse(space.notebook(work.id)) as Notebook, retired: JSON.parse(space.retiredEverywhere(work.id)) as RetiredPlace[] }) : null,
    [space, work?.id],
  );
  // What was read of the work she was in before is not this one's.
  const read = { ...last, value: last.value?.of === work?.id ? last.value : null };
  const { notice, say, hush } = useNotice();

  /** Puts back what the last action changed; when the file changed since, says so and writes nothing. */
  const takeBack = (token: string) => {
    if (!space || !work) return;
    if (!ask(() => space.takeBack(work.id, token)).ok) say({ text: es.notebook.pages.changedSince });
    read.reload();
  };

  /** Does one thing to the notebook and says it, with the way back when there is one; says why when it could not. */
  const act = (done: string, write: (workId: string) => Answered): MarkedEntry | null => {
    if (!work) return null;
    const outcome: Outcome<MarkedEntry> = ask<MarkedEntry>(() => write(work.id));
    read.reload();
    if (!outcome.ok) {
      say({ text: outcome.stale ? es.notebook.entry.conflict : es.notebook.pages.failed });
      return null;
    }
    const token = outcome.value.undo.undo;
    say(token ? { text: done, action: es.notebook.pages.undo, act: () => takeBack(token) } : { text: done });
    return outcome.value;
  };

  /** The entries of one kind, newest first as the engine gives them. */
  const entries = (kind: string): readonly NotebookEntry[] => read.value?.book.sections.find((section) => section.kind === kind)?.entries ?? [];

  return { space, work, view, read, entries, act, notice, say, hush };
}

/** A field written where it stands, with «Guardar» and «Cancelar». The words are the caller's, held while she is away. */
export function InPlace({
  testID,
  label,
  placeholder,
  value,
  onChange,
  onSave,
  onCancel,
  save,
  hint,
}: {
  testID: string;
  label: string;
  placeholder: string;
  value: string;
  onChange: (text: string) => void;
  /** Whether it was taken. */
  onSave: () => boolean;
  onCancel: () => void;
  save: string;
  hint?: string;
}) {
  const p = usePalette();
  const [failed, setFailed] = useState(false);
  return (
    <View style={{ gap: 8 }}>
      <TextInput
        testID={`${testID}-title`}
        accessibilityLabel={label}
        placeholder={placeholder}
        placeholderTextColor={p.ink3}
        value={value}
        onChangeText={onChange}
        multiline
        autoFocus
        style={[prose(false), { minHeight: 66, padding: 10, borderRadius: 10, borderWidth: 1, borderColor: p.line2, backgroundColor: p.raised, fontSize: 16, lineHeight: 23, color: p.ink, textAlignVertical: 'top' }]}
      />
      {failed ? <Text accessibilityRole="alert" style={{ fontSize: 13, color: p.ink }}>{es.notebook.pages.failed}</Text> : null}
      <View style={{ flexDirection: 'row', alignItems: 'center', flexWrap: 'wrap', gap: 10 }}>
        <Btn small variant="secondary" label={save} disabled={value.trim() === ''} onPress={() => setFailed(!onSave())} testID={`${testID}-create`} />
        <Btn small variant="quiet" label={es.notebook.pages.cancel} onPress={onCancel} testID={`${testID}-cancel`} />
        {hint ? <Text style={{ flexShrink: 1, fontSize: 13, color: p.ink3 }}>{hint}</Text> : null}
      </View>
    </View>
  );
}

/** The iPad's page starts with its name and what it is for; the iPhone has the name in its bar, and a shorter line. */
export function PageHead({ title, lead, short }: { title: string; lead: string; short: string }) {
  const p = usePalette();
  if (!useWide()) return <Text style={{ marginHorizontal: 4, marginBottom: 12, fontSize: 15, lineHeight: 20, color: p.ink2 }}>{short}</Text>;
  return (
    <View style={{ marginTop: 20 }}>
      <Text accessibilityRole="header" style={{ fontFamily: PROSE_FONT_MEDIUM, fontSize: 32, lineHeight: 40, color: p.ink }}>{title}</Text>
      <Text style={{ marginTop: 6, fontSize: 14, lineHeight: 22, color: p.ink2 }}>{lead}</Text>
    </View>
  );
}

/** `.vv-chip`: the filters of the page, the chosen one tinted. On the iPhone they run past the edge and are scrolled. */
export function Filters<T extends string>({ options, value, onChange, label }: { options: readonly { value: T; label: string }[]; value: T; onChange: (value: T) => void; label: string }) {
  const p = usePalette();
  const wide = useWide();
  const chips = options.map((option) => {
    const on = option.value === value;
    return (
      <Pressable
        key={option.value}
        testID={`seg-${option.value}`}
        accessibilityRole="tab"
        accessibilityState={{ selected: on }}
        onPress={() => onChange(option.value)}
        hitSlop={{ top: wide ? 10 : 5, bottom: wide ? 10 : 5 }}
        style={{ minHeight: wide ? 24 : 34, justifyContent: 'center', paddingHorizontal: wide ? 9 : 13, borderRadius: 17, backgroundColor: on ? p.mossTint : p.sunk }}
      >
        <Text style={{ fontSize: wide ? 12 : 15, fontWeight: on ? '500' : '400', color: on ? p.mossInk : p.ink2 }}>{option.label}</Text>
      </Pressable>
    );
  });
  if (wide) return <View accessibilityRole="tablist" accessibilityLabel={label} style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 6, marginTop: 6, marginBottom: 12 }}>{chips}</View>;
  return (
    <ScrollView horizontal accessibilityRole="tablist" accessibilityLabel={label} showsHorizontalScrollIndicator={false} style={{ marginHorizontal: -16, marginBottom: 12, flexGrow: 0 }} contentContainerStyle={{ paddingHorizontal: 16, gap: 6 }}>
      {chips}
    </ScrollView>
  );
}

export interface EntryLine {
  readonly id: string;
  readonly title: string;
  readonly meta: string;
  /** Where it stands; empty when there is nothing to say. */
  readonly state: string;
  readonly stressed?: boolean;
}

/** One entry in the list: its name, when and whom it touches, and where it stands. A press shows it; the list does not move. */
function Line({ line, first, chosen, onPress, testID }: { line: EntryLine; first: boolean; chosen: boolean; onPress: () => void; testID: string }) {
  const p = usePalette();
  const wide = useWide();
  const state = line.state ? (
    <Text style={{ fontSize: wide ? 12 : 14, lineHeight: wide ? 20 : 19, color: line.stressed ? p.ink : p.ink3, fontWeight: line.stressed ? '600' : '400' }}>{line.state}</Text>
  ) : null;
  // The chosen row of the iPad is a card drawn inside its own box, so that nothing else in the list moves.
  const card = wide && chosen;
  return (
    <Pressable
      testID={testID}
      accessibilityRole="button"
      accessibilityState={{ selected: chosen }}
      accessibilityLabel={[line.title, line.meta, line.state].filter(Boolean).join(', ')}
      onPress={onPress}
      style={{ minHeight: 44, paddingVertical: wide ? 13 : 11, paddingHorizontal: wide ? 14 : 16, marginHorizontal: wide ? -14 : 0, borderRadius: card ? 12 : 0, backgroundColor: card ? p.raised : 'transparent', boxShadow: card ? `inset 0 0 0 1px ${p.line}` : undefined }}
    >
      {first && !wide ? null : <View style={{ position: 'absolute', top: 0, left: 0, right: 0, height: 1, backgroundColor: card ? 'transparent' : p.line }} />}
      <View style={{ flexDirection: 'row', gap: 14 }}>
        <Text style={{ flex: 1, fontSize: wide ? 14 : 17, lineHeight: wide ? 20 : 22, fontWeight: '600', color: p.ink }}>{line.title}</Text>
        {wide ? state : null}
      </View>
      <Text style={{ marginTop: wide ? 4 : 2, fontSize: wide ? 12 : 14, lineHeight: wide ? 18 : 19, color: p.ink3 }}>{line.meta}</Text>
      {wide ? null : state}
    </Pressable>
  );
}

/** The entries of a page: a grouped list on the iPhone, ruled rows on the page on the iPad. */
export function EntryList({ lines, chosen, onPress, prefix }: { lines: readonly EntryLine[]; chosen: string | null; onPress: (id: string) => void; prefix: string }) {
  const wide = useWide();
  const rows = lines.map((line, at) => <Line key={line.id} testID={`${prefix}-${line.id}`} line={line} first={at === 0} chosen={line.id === chosen} onPress={() => onPress(line.id)} />);
  return wide ? <View>{rows}</View> : <Group>{rows}</Group>;
}

/**
 * Which entry has its detail out: the one she pressed, or the one a link names. The iPad shows the first of the list until she
 * presses another or closes it; the iPhone shows none until she presses one.
 */
export function useChosen(shown: readonly { id: string }[], linked: string | undefined) {
  const wide = useWide();
  const [picked, setPicked] = useState<string | null | undefined>(linked);
  const first = shown[0]?.id ?? null;
  const onList = shown.some((line) => line.id === picked);
  // What the iPad shows stays: a save or a mark that reorders the list does not change the detail under her.
  if (wide && picked !== null && !onList && first !== null) setPicked(first);
  return {
    wide,
    openId: picked ?? null,
    pick: (id: string) => setPicked(id),
    close: () => setPicked(null),
    /** Another filter: the iPad goes to its first row, the iPhone shows nothing. */
    filtered: () => setPicked(wide ? undefined : null),
    /** After an action the iPhone's sheet goes, so that what was done and «Deshacer» are seen. */
    done: () => {
      if (!wide) setPicked(null);
    },
  };
}

/** The detail of an entry: the column at the right of the iPad's page, the iPhone's sheet over it. */
export function EntryDetail({ meta, title, state, stressed, onClose, children }: { meta: string; title: ReactNode; state: string; stressed?: boolean; onClose: () => void; children: ReactNode }) {
  const p = usePalette();
  if (!useWide()) {
    return (
      <BoardDetail testID="entry-detail" over={meta} title={title} onClose={onClose}>
        {children}
      </BoardDetail>
    );
  }
  return (
    <SidePanel testID="entry-detail" header={null}>
      <View style={{ flexDirection: 'row', alignItems: 'flex-start', gap: 8, paddingTop: 18, paddingLeft: 6 }}>
        <View style={{ flex: 1 }}>
          <Text style={{ fontSize: 12, lineHeight: 18, color: p.ink3 }}>{meta}</Text>
          <Text accessibilityRole="header" style={{ marginTop: 2, fontSize: 16, lineHeight: 23, fontWeight: '600', color: p.ink }}>{title}</Text>
          {state ? <Text style={{ marginTop: 4, fontSize: 12, color: stressed ? p.ink : p.ink3, fontWeight: stressed ? '600' : '400' }}>{state}</Text> : null}
        </View>
        <IconButton name="x" label={touched.close} color={p.ink2} onPress={onClose} testID="entry-detail-x" />
      </View>
      <View style={{ marginTop: 14, marginHorizontal: 6, paddingTop: 14, borderTopWidth: 1, borderTopColor: p.line }}>{children}</View>
    </SidePanel>
  );
}

/** The actions of a detail: full width one under another on the iPhone, small ones side by side on the iPad. */
export function DetailActions({ children }: { children: ReactNode }) {
  return <View style={useWide() ? { flexDirection: 'row', flexWrap: 'wrap', columnGap: 4, marginTop: 4, marginLeft: -8 } : { gap: 8, marginTop: 14 }}>{children}</View>;
}

/** `main` is the one drawn as a button; the others are words. */
export function DetailAction({ label, main, onPress, testID }: { label: string; main?: boolean; onPress: () => void; testID: string }) {
  const p = usePalette();
  if (!useWide()) return <Btn wide variant={main ? 'secondary' : 'quiet'} label={label} onPress={onPress} testID={testID} />;
  return (
    <Pressable testID={testID} accessibilityRole="button" accessibilityLabel={label} onPress={onPress} style={{ minHeight: 44, justifyContent: 'center' }}>
      <View style={{ minHeight: 26, justifyContent: 'center', paddingHorizontal: 8, borderRadius: 7, borderWidth: 1, borderColor: main ? p.line : 'transparent', backgroundColor: main ? p.raised : 'transparent' }}>
        <Text style={{ fontSize: 12, fontWeight: '600', color: main ? p.ink : p.ink2 }}>{label}</Text>
      </View>
    </Pressable>
  );
}
