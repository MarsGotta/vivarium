// Decisiones (P16, `iPhoneDecisiones`, `iPadDecisiones`): what she decided, newest first, each with where it stands. A press shows
// one in a sheet on the iPhone and at the right on the iPad, with actions that can be taken back; a new one is written at the top.
import { router, useLocalSearchParams } from 'expo-router';
import { useState } from 'react';
import { Pressable, Text, View } from 'react-native';
import { es } from '@ui/copy/es';
import type { DecisionMark } from '@engine/bindings';
import type { DecisionFilter } from '@ui/rules/notebook/notebook';

import { heldText, useHeldText } from '../../platform/held-text';
import { openPart, openRoot } from '../../space/routes';
import { decisionRows, decisionTabs, filterDecisions, placesOf, type DecisionRow } from './cuaderno-model';
import { decisionsCopy, notebook } from '../../copy/notebook-copy';
import { usePalette } from '../../theme/palette';
import { NoticeBar, useWide } from '../../ui/board';
import { Icon } from '../../ui/Icon';
import { Quiet } from '../../ui/page-parts';
import { SearchedPage } from '../search/searched-page';
import { DecisionsGaps } from '../../ui/skeletons';
import { DetailAction, DetailActions, EntryDetail, EntryList, Filters, InPlace, PageHead, useChosen, useNotebook } from './notebook-parts';
import { Found, FoundElsewhere, inEntries, inEntry, useFoundEntry } from '../search/found';

type Notes = ReturnType<typeof useNotebook>;
type Chosen = ReturnType<typeof useChosen>;

/** Opens what still tells the old version, or the decision's part. */
function goTo(work: string, row: DecisionRow): void {
  const place = row.place;
  if (!place) return;
  if (place.kind === 'root') openRoot(work, place.id);
  else openPart(work, place.id, place.name);
}

/** What can be done with the decision whose detail is out. On the iPhone the sheet goes before she is taken elsewhere. */
function Actions({ notes, row, chosen, onEdit }: { notes: Notes; row: DecisionRow; chosen: Chosen; onEdit: () => void }) {
  const words = es.notebook.pages;
  const mark = (to: DecisionMark, done: string) => {
    if (notes.act(done, (work) => notes.space!.markDecision(work, row.id, row.entry.revision, JSON.stringify(to)))) chosen.done();
  };
  const go = () => {
    chosen.done();
    goTo(notes.work?.id ?? '', row);
  };
  return (
    <DetailActions>
      {row.place ? (
        <>
          {row.place.kind === 'entry' ? null : <DetailAction main label={words.goTo} testID={`go-${row.id}`} onPress={go} />}
          <DetailAction label={words.settled} testID={`settled-${row.id}`} onPress={() => mark('settled', words.markedSettled)} />
        </>
      ) : null}
      {row.standing === 'retired' ? (
        <DetailAction label={words.restore} testID={`restore-${row.id}`} onPress={() => mark('restored', words.markedRestored)} />
      ) : (
        <>
          <DetailAction label={words.edit} testID={`edit-${row.id}`} onPress={onEdit} />
          <DetailAction label={words.retire} testID={`retire-${row.id}`} onPress={() => mark('retired', words.markedRetired)} />
        </>
      )}
    </DetailActions>
  );
}

/** The decision's words, edited in its detail: what it decided, or else its text, or else its title. */
function Edit({ notes, row, onDone, onSaved }: { notes: Notes; row: DecisionRow; onDone: () => void; onSaved: () => void }) {
  const field = row.entry.decision !== null ? 'decision' : row.entry.text.trim() ? 'text' : 'title';
  const before = field === 'decision' ? (row.entry.decision ?? '') : field === 'text' ? row.entry.text : row.entry.title;
  const [text, setText] = useHeldText(`entry:${row.id}`, before);
  const leave = () => {
    setText('');
    onDone();
  };
  const save = () => {
    // Nothing changed is nothing to write.
    if (text === before) {
      leave();
      return true;
    }
    if (!notes.act(es.notebook.pages.savedDecision, (work) => notes.space!.editNotebookEntry(work, row.id, row.entry.revision, JSON.stringify({ [field]: text })))) return false;
    leave();
    onSaved();
    return true;
  };
  return <InPlace testID="edit-decision" label={es.notebook.pages.written} placeholder={es.notebook.pages.write} value={text} onChange={setText} onSave={save} onCancel={leave} save={es.notebook.pages.save} />;
}

/** The detail of a decision: what it says and its actions, or the field where it is being changed. */
function Decision({ notes, row, chosen }: { notes: Notes; row: DecisionRow; chosen: Chosen }) {
  const p = usePalette();
  // Words of hers half written in it bring the field back, whatever she pressed in between.
  const [editing, setEditing] = useState(() => heldText(`entry:${row.id}`) !== undefined);
  return (
    <EntryDetail meta={row.meta} title={<Found text={row.title} here={inEntry(row.id)} />} state={row.label} stressed={row.standing === 'pending'} onClose={chosen.close}>
      {editing ? (
        <Edit notes={notes} row={row} onDone={() => setEditing(false)} onSaved={chosen.done} />
      ) : (
        <>
          {row.said || row.still ? <Text style={{ fontSize: chosen.wide ? 13 : 16, lineHeight: chosen.wide ? 21 : 23, color: chosen.wide ? p.ink2 : p.ink }}><Found text={[row.said, row.still].filter(Boolean).join(' ')} here={inEntry(row.id)} /></Text> : null}
          <FoundElsewhere here={inEntry(row.id)} drawn={[row.title, [row.said, row.still].filter(Boolean).join(' ')]} />
          <Actions notes={notes} row={row} chosen={chosen} onEdit={() => setEditing(true)} />
        </>
      )}
    </EntryDetail>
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
  const wide = useWide();
  if (!open && !value) {
    // The iPhone writes a new one from the «+» of its bar; the iPad and a revision's detail have the line to press.
    if (!wide) return null;
    return (
      <Pressable testID="write-decision" accessibilityRole="button" onPress={onOpen} style={{ minHeight: 44, flexDirection: 'row', alignItems: 'center', gap: 8, paddingHorizontal: 14, marginTop: 20, marginBottom: 12, borderRadius: 12, borderWidth: 1, borderColor: p.line, backgroundColor: p.raised }}>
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
  const { read, view, work } = notes;
  const rows = read.value && view ? decisionRows(read.value.book, read.value.retired, placesOf(view)) : null;
  const shown = rows ? filterDecisions(rows, filter) : [];
  const chosen = useChosen(shown, linked);
  useFoundEntry('decision', (id) => {
    setFilter('all');
    chosen.pick(id);
  });
  const row = rows?.find((found) => found.id === chosen.openId);
  const detail = row ? <Decision key={row.id} notes={notes} row={row} chosen={chosen} /> : null;
  const choose = (next: DecisionFilter) => {
    setFilter(next);
    chosen.filtered();
  };
  return (
    <SearchedPage
      testID="decisions"
      searched={inEntries('decision')}
      title={notebook.decisions}
      back={{ label: notebook.back, onPress: () => router.navigate('/cuaderno') }}
      actions={chosen.wide ? [] : [{ label: decisionsCopy.new, icon: 'plus', onPress: () => setWriting(true), testID: 'new-decision' }]}
      max={760}
      panel={chosen.wide ? detail : null}
      over={<>{chosen.wide ? null : detail}<NoticeBar notice={notes.notice} onDone={notes.hush} /></>}
    >
      {rows ? (
        <>
          <PageHead title={notebook.decisions} lead={es.notebook.sections.decision.hint} short={es.notebook.pages.shortDecisions} />
          <NewDecision key={work?.id} notes={notes} open={writing} onOpen={() => setWriting(true)} onClose={() => setWriting(false)} />
          <Filters options={decisionTabs(rows).map((tab) => ({ value: tab.filter, label: tab.label }))} value={filter} onChange={choose} label={es.notebook.filter.label} />
          {shown.length > 0 ? (
            <EntryList prefix="decision" chosen={chosen.openId} onPress={chosen.pick} lines={shown.map((one) => ({ id: one.id, title: one.title, meta: one.meta, state: one.label, stressed: one.standing === 'pending' }))} />
          ) : (
            <Quiet>{rows.length === 0 ? es.notebook.sections.decision.empty : es.notebook.pages.nothing}</Quiet>
          )}
        </>
      ) : read.failed ? (
        <Quiet>{notebook.failed}</Quiet>
      ) : (
        <DecisionsGaps />
      )}
    </SearchedPage>
  );
}
