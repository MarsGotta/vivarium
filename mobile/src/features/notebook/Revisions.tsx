// Revisiones (P16, `iPhoneRevisiones`, `iPadRevisiones`): what was redone in each part and why, the ones of a part together. The
// change notes itself; the reason is the author's, written in the detail a press brings out, and nothing asks for it.
import { router, useLocalSearchParams } from 'expo-router';
import { useState } from 'react';
import { Text, View } from 'react-native';
import { es } from '@ui/copy/es';
import type { BranchNode, NotebookEntry } from '@engine/bindings';
import { byPart } from '@ui/rules/notebook/notebook';
import { partName } from '@ui/rules/notebook/notebook-lines';
import { type Revision as RevisionLine, type RevisionFilter, passesRevision, revisionFilters, revisionOf } from '@ui/rules/notebook/revisions';

import { heldText, useHeldText } from '../../platform/held-text';
import { openPart } from '../../space/routes';
import { notebook } from '../../copy/notebook-copy';
import { usePalette } from '../../theme/palette';
import { NoticeBar, TextAction } from '../../ui/board';
import { prose } from '../../ui/kit';
import { Quiet } from '../../ui/page-parts';
import { SearchedPage } from '../search/searched-page';
import { DecisionsGaps } from '../../ui/skeletons';
import { NewDecision } from './Decisions';
import { DetailAction, DetailActions, EntryDetail, EntryList, Filters, InPlace, PageHead, useChosen, useNotebook } from './notebook-parts';
import { Found, FoundElsewhere, inEntries, inEntry, useFoundEntry } from '../search/found';

type Notes = ReturnType<typeof useNotebook>;
type Chosen = ReturnType<typeof useChosen>;

interface RevisionRow extends RevisionLine {
  /** The part it is about, as a list names it; empty when it is about none. */
  readonly part: string;
}

export function revisionRows(entries: readonly NotebookEntry[], nodes: readonly BranchNode[]): RevisionRow[] {
  return byPart(entries).map((entry) => {
    const node = nodes.find((found) => found.id === entry.about);
    return { ...revisionOf(entry, node), part: node ? partName(node, nodes) : (entry.aboutName ?? '') };
  });
}

/** How the passage read and how it reads, in the colours of what goes and what comes. */
function Both({ id, before, after }: { id: string; before: string; after: string }) {
  const p = usePalette();
  const label = { marginTop: 14, marginBottom: 4, fontSize: 13, lineHeight: 18, color: p.ink3, textTransform: 'uppercase', letterSpacing: 0.26 } as const;
  const passage = [prose(false), { fontSize: 17, lineHeight: 26 }];
  return (
    <View>
      <Text style={label}>{es.notebook.pages.before}</Text>
      <Text style={passage}>
        <Text style={{ color: p.del, backgroundColor: p.delBg, textDecorationLine: 'line-through' }}>
          <Found serif text={before} here={inEntry(id)} />
        </Text>
      </Text>
      <Text style={label}>{es.notebook.pages.after}</Text>
      <Text style={passage}>
        <Text style={{ color: p.add, backgroundColor: p.addBg }}>
          <Found serif text={after} here={inEntry(id)} />
        </Text>
      </Text>
    </View>
  );
}

/** The reason, read, or written where it stands, with the way to change it among the actions. */
function useReason(notes: Notes, row: RevisionRow, onSaved: () => void) {
  const { entry } = row;
  const words = es.notebook.pages;
  const [text, setText] = useHeldText(`reason:${entry.id}`);
  const [editing, setEditing] = useState(text !== '');
  const begin = () => {
    setText(entry.text);
    setEditing(true);
  };
  const leave = () => {
    setText('');
    setEditing(false);
  };
  const save = () => {
    if (text === entry.text) {
      leave();
      return true;
    }
    if (!notes.act(words.savedReason, (work) => notes.space!.editNotebookEntry(work, entry.id, entry.revision, JSON.stringify({ text: text.trim() })))) return false;
    leave();
    onSaved();
    return true;
  };
  const field = <InPlace testID="reason" label={words.why} placeholder={words.whyHint} value={text} onChange={setText} onSave={save} onCancel={leave} save={words.done} />;
  return { editing, begin, field };
}

/** The detail of a revision: the reason, how the passage read and reads, and where to go from it. */
function Revision({ notes, row, chosen }: { notes: Notes; row: RevisionRow; chosen: Chosen }) {
  const p = usePalette();
  const { entry } = row;
  const words = es.notebook.pages;
  // «Convertir en decisión» writes it here: nothing is written down until she saves it.
  const held = `decision-from:${entry.id}`;
  const [deciding, setDeciding] = useState(() => heldText(`${held}:${notes.work?.id ?? ''}`) !== undefined);
  const reason = useReason(notes, row, chosen.done);
  const go = () => {
    chosen.done();
    openPart(notes.work?.id ?? '', entry.about ?? '', row.part);
  };
  return (
    <EntryDetail meta={row.meta} title={<Found text={entry.title} here={inEntry(entry.id)} />} state={row.reason ? '' : words.noReasonShort} onClose={chosen.close}>
      {reason.editing ? reason.field : row.reason ? <Text style={{ fontSize: chosen.wide ? 13 : 16, lineHeight: chosen.wide ? 21 : 23, color: chosen.wide ? p.ink2 : p.ink }}><Found text={row.reason} here={inEntry(entry.id)} /></Text> : (
        <TextAction label={words.writeWhy} testID={`why-${entry.id}`} onPress={reason.begin} />
      )}
      <FoundElsewhere here={inEntry(entry.id)} drawn={[entry.title, row.reason, entry.before ?? '', entry.after ?? '']} />
      {entry.before ? <Both id={entry.id} before={entry.before} after={entry.after ?? ''} /> : null}
      <DetailActions>
        {entry.about && entry.after ? <DetailAction main label={words.goTo} testID={`go-${entry.id}`} onPress={go} /> : null}
        {row.reason && !reason.editing ? <DetailAction label={words.changeReason} testID={`why-${entry.id}`} onPress={reason.begin} /> : null}
        <DetailAction label={words.toDecision} testID={`to-decision-${entry.id}`} onPress={() => setDeciding(true)} />
      </DetailActions>
      {deciding ? <NewDecision notes={notes} open holdAs={held} initial={row.reason || entry.title} onOpen={() => setDeciding(true)} onClose={() => setDeciding(false)} /> : null}
    </EntryDetail>
  );
}

export function Revisions() {
  const notes = useNotebook();
  const [filter, setFilter] = useState<RevisionFilter>('all');
  // A link may name the revision that is open.
  const linked = useLocalSearchParams<{ entry?: string }>().entry;
  const { read, view } = notes;
  const rows = read.value && view ? revisionRows(notes.entries('revision'), view.nodes) : null;
  const words = es.notebook.pages;
  const tabs = revisionFilters(rows ?? [], view?.installments !== false).map(({ filter: value, label }) => ({ value, label }));
  const shown = rows?.filter((row) => passesRevision(row, filter)) ?? [];
  const lines = shown.map((row) => ({ id: row.entry.id, title: row.entry.title, meta: row.meta, state: row.reason ? '' : words.noReasonShort }));
  const chosen = useChosen(lines, linked);
  useFoundEntry('revision', (id) => {
    setFilter('all');
    chosen.pick(id);
  });
  const row = rows?.find((found) => found.entry.id === chosen.openId);
  const detail = row ? <Revision key={row.entry.id} notes={notes} row={row} chosen={chosen} /> : null;
  const choose = (next: RevisionFilter) => {
    setFilter(next);
    chosen.filtered();
  };
  return (
    <SearchedPage
      testID="revisions"
      searched={inEntries('revision')}
      title={notebook.revisions}
      back={{ label: notebook.back, onPress: () => router.navigate('/cuaderno') }}
      max={760}
      panel={chosen.wide ? detail : null}
      over={<>{chosen.wide ? null : detail}<NoticeBar notice={notes.notice} onDone={notes.hush} /></>}
    >
      {rows ? (
        <>
          <PageHead title={notebook.revisions} lead={es.notebook.sections.revision.hint} short={words.shortRevisions} />
          {rows.length > 0 ? <Filters options={tabs} value={filter} onChange={choose} label={es.notebook.sections.revision.name} /> : null}
          {shown.length > 0 ? <EntryList prefix="revision" chosen={chosen.openId} onPress={chosen.pick} lines={lines} /> : <Quiet>{rows.length === 0 ? es.notebook.sections.revision.empty : words.nothing}</Quiet>}
        </>
      ) : read.failed ? (
        <Quiet>{notebook.failed}</Quiet>
      ) : (
        <DecisionsGaps />
      )}
    </SearchedPage>
  );
}
