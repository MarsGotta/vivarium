// Decisiones (P16, `iPhoneDecisiones`, `iPadDecisiones`): what she decided, newest first, each with where it stands. One opens and is
// edited where it is, with actions that can be taken back; a new one is written at the top. Read from the work's notebook.
import { router, useLocalSearchParams } from 'expo-router';
import { useState } from 'react';
import { Pressable, Text, View } from 'react-native';
import { es } from '@ui/copy/es';
import type { DecisionMark } from '@engine/bindings';
import type { DecisionFilter } from '@ui/rules/notebook';

import { useHeldText } from '../lib/held-text';
import { decisionRows, decisionTabs, filterDecisions, placesOf, type DecisionRow } from '../model/cuaderno';
import { decisionsCopy, notebook } from '../model/notebook-copy';
import { usePalette } from '../theme/palette';
import { NoticeBar, TextAction } from '../ui/board';
import { Icon } from '../ui/Icon';
import { Group, prose } from '../ui/kit';
import { Page, Quiet, Seg } from '../ui/page';
import { DecisionsGaps } from '../ui/skeletons';
import { InPlace, useNotebook } from './notebook-parts';

type Notes = ReturnType<typeof useNotebook>;

/** `.vm-dot`: moss when the decision is held in the text, a hollow ring while it waits for it, a quiet one when it was retired. */
function Dot({ standing }: { standing: DecisionRow['standing'] }) {
  const p = usePalette();
  const waiting = standing === 'pending';
  return (
    <View
      style={{
        width: 8,
        height: 8,
        borderRadius: 4,
        backgroundColor: waiting ? 'transparent' : standing === 'retired' ? p.ink4 : p.moss,
        boxShadow: waiting ? `inset 0 0 0 2px ${p.hilo[1]}` : undefined,
      }}
    />
  );
}

/** Opens what still tells the old version, or the decision's part. */
function goTo(work: string, row: DecisionRow): void {
  const place = row.place;
  if (!place) return;
  if (place.kind === 'root') router.push({ pathname: '/raiz', params: { work, root: place.id } });
  else router.push({ pathname: '/escribir', params: { work, part: place.id, title: place.name } });
}

/** What can be done with an open decision. */
function Actions({ notes, row, onEdit }: { notes: Notes; row: DecisionRow; onEdit: () => void }) {
  const words = es.notebook.pages;
  const mark = (to: DecisionMark, done: string) => notes.act(done, (work) => notes.space!.markDecision(work, row.id, row.entry.revision, JSON.stringify(to)));
  return (
    <View style={{ flexDirection: 'row', flexWrap: 'wrap', columnGap: 18 }}>
      {row.place ? (
        <>
          {row.place.kind === 'entry' ? null : <TextAction label={words.goTo} testID={`go-${row.id}`} onPress={() => goTo(notes.work?.id ?? '', row)} />}
          <TextAction label={words.settled} testID={`settled-${row.id}`} onPress={() => mark('settled', words.markedSettled)} />
        </>
      ) : null}
      {row.standing === 'retired' ? (
        <TextAction label={words.restore} testID={`restore-${row.id}`} onPress={() => mark('restored', words.markedRestored)} />
      ) : (
        <>
          <TextAction label={words.edit} testID={`edit-${row.id}`} onPress={onEdit} />
          <TextAction label={words.retire} testID={`retire-${row.id}`} muted onPress={() => mark('retired', words.markedRetired)} />
        </>
      )}
    </View>
  );
}

/** The decision's words, edited where they are: what it decided, or else its text, or else its title. */
function Edit({ notes, row, onDone }: { notes: Notes; row: DecisionRow; onDone: () => void }) {
  const field = row.entry.decision !== null ? 'decision' : row.entry.text.trim() ? 'text' : 'title';
  const before = field === 'decision' ? (row.entry.decision ?? '') : field === 'text' ? row.entry.text : row.entry.title;
  const [text, setText] = useHeldText(`entry:${row.id}`, before);
  const leave = () => {
    setText('');
    onDone();
  };
  const save = () => {
    // Nothing changed is nothing to write.
    if (text !== before) {
      const saved = notes.act(es.notebook.pages.savedDecision, (work) => notes.space!.editNotebookEntry(work, row.id, row.entry.revision, JSON.stringify({ [field]: text })));
      if (!saved) return false;
    }
    leave();
    return true;
  };
  return <InPlace testID="edit-decision" label={es.notebook.pages.written} placeholder={es.notebook.pages.write} value={text} onChange={setText} onSave={save} onCancel={leave} save={es.notebook.pages.save} />;
}

/** `.vm-dec`: a decision, with its standing and day above, its words in prose and the places it touches below. */
function Decision({ notes, row, first, open, onToggle }: { notes: Notes; row: DecisionRow; first: boolean; open: boolean; onToggle: () => void }) {
  const p = usePalette();
  const [editing, setEditing] = useState(false);
  return (
    <View style={{ paddingVertical: 12, paddingHorizontal: 16 }}>
      {first ? null : <View style={{ position: 'absolute', top: 0, left: 16, right: 0, height: 1, backgroundColor: p.line }} />}
      <Pressable
        testID={`decision-${row.id}`}
        accessibilityRole="button"
        accessibilityState={{ expanded: open }}
        accessibilityLabel={[row.label, row.day, row.text, row.where].filter(Boolean).join(', ')}
        onPress={onToggle}
      >
        <View style={{ flexDirection: 'row', alignItems: 'center', gap: 8 }}>
          <Dot standing={row.standing} />
          <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{row.label}</Text>
          {row.day ? <Text style={{ marginLeft: 'auto', fontSize: 13, lineHeight: 18, color: p.ink3 }}>{row.day}</Text> : null}
        </View>
        {editing ? null : <Text style={[prose(false), { marginTop: 4, fontSize: 16, lineHeight: 23, color: p.ink }]}>{row.text}</Text>}
        {row.where ? (
          <View style={{ flexDirection: 'row', alignItems: 'center', gap: 8, marginTop: 6 }}>
            <Icon name="link" size={14} color={p.ink3} />
            <Text style={{ flexShrink: 1, fontSize: 13, lineHeight: 18, color: p.ink3 }}>{row.where}</Text>
          </View>
        ) : null}
      </Pressable>
      {editing ? (
        <View style={{ marginTop: 8 }}>
          <Edit notes={notes} row={row} onDone={() => setEditing(false)} />
        </View>
      ) : open ? (
        <Actions notes={notes} row={row} onEdit={() => setEditing(true)} />
      ) : null}
    </View>
  );
}

/** «Escribe lo que has decidido…», at the top of the page. */
export function NewDecision({ notes, open, onOpen, onClose, initial = '', holdAs = 'decision' }: { notes: Notes; open: boolean; onOpen: () => void; onClose: () => void; initial?: string; holdAs?: string }) {
  const p = usePalette();
  // Held outside the field: the page around it is drawn again when the window crosses the iPad's breakpoint.
  const [value, setValue] = useHeldText(`${holdAs}:${notes.work?.id ?? ''}`, initial);
  const leave = () => {
    setValue('');
    onClose();
  };
  const save = () => {
    const made = notes.act(es.notebook.pages.savedDecision, (work) => notes.space!.writeDownDecision(work, value.trim()));
    if (made) leave();
    return !!made;
  };
  if (!open && !value) {
    return (
      <Pressable testID="write-decision" accessibilityRole="button" onPress={onOpen} style={{ minHeight: 44, flexDirection: 'row', alignItems: 'center', gap: 8, paddingHorizontal: 14, marginBottom: 12, borderRadius: 12, borderWidth: 1, borderColor: p.line, backgroundColor: p.raised }}>
        <Icon name="plus" size={16} color={p.moss} />
        <Text style={{ fontSize: 14, color: p.ink3 }}>{es.notebook.pages.write}</Text>
      </Pressable>
    );
  }
  return (
    <View style={{ marginBottom: 12 }}>
      <InPlace testID="new-decision" label={es.notebook.pages.written} placeholder={es.notebook.pages.write} value={value} onChange={setValue} onSave={save} onCancel={leave} save={es.notebook.pages.save} hint={es.notebook.pages.saveHint} />
    </View>
  );
}

export function Decisions() {
  const notes = useNotebook();
  const [filter, setFilter] = useState<DecisionFilter>('all');
  const [writing, setWriting] = useState(false);
  // A link may name the decision that is open.
  const linked = useLocalSearchParams<{ entry?: string }>().entry;
  const [open, setOpen] = useState<string | null>(linked ?? null);
  const { read, view, work } = notes;
  const rows = read.value && view ? decisionRows(read.value.book, read.value.retired, placesOf(view)) : null;
  const shown = rows ? filterDecisions(rows, filter) : [];
  return (
    <Page
      testID="decisions"
      title={notebook.decisions}
      back={{ label: notebook.back, onPress: () => router.navigate('/cuaderno') }}
      actions={[{ label: decisionsCopy.new, icon: 'plus', onPress: () => setWriting(true), testID: 'new-decision' }]}
      max={680}
      over={<NoticeBar notice={notes.notice} onDone={notes.hush} />}
    >
      {rows ? (
        <>
          <NewDecision key={work?.id} notes={notes} open={writing} onOpen={() => setWriting(true)} onClose={() => setWriting(false)} />
          <Seg options={decisionTabs(rows).map((tab) => ({ value: tab.filter, label: tab.label }))} value={filter} onChange={setFilter} label={es.notebook.filter.label} />
          {shown.length > 0 ? (
            <Group>
              {shown.map((row, at) => (
                <Decision key={row.id} notes={notes} row={row} first={at === 0} open={open === row.id} onToggle={() => setOpen(open === row.id ? null : row.id)} />
              ))}
            </Group>
          ) : (
            <Quiet>{rows.length === 0 ? es.notebook.sections.decision.empty : es.notebook.filter.none}</Quiet>
          )}
        </>
      ) : read.failed ? (
        <Quiet>{notebook.failed}</Quiet>
      ) : (
        <DecisionsGaps />
      )}
    </Page>
  );
}
