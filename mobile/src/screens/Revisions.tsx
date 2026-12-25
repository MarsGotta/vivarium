// Revisiones (P16, `iPhoneRevisiones`, `iPadRevisiones`): what was redone in each part and why, the ones of a part together. The
// change notes itself; the reason is the author's, written where the entry opens, and nothing asks for it.
import { router, useLocalSearchParams } from 'expo-router';
import { useState } from 'react';
import { Pressable, Text, View } from 'react-native';
import { es, fill } from '@ui/copy/es';
import type { BranchNode, NotebookEntry } from '@engine/bindings';
import { wholeLine } from '@ui/features/notebook/notebook-rules';
import { byPart } from '@ui/rules/notebook';
import { partName } from '@ui/rules/notebook-lines';

import { useHeldText } from '../lib/held-text';
import { dayMonth } from '../model/cuaderno';
import { partWords } from '../model/metrics';
import { notebook } from '../model/notebook-copy';
import { usePalette } from '../theme/palette';
import { NoticeBar, TextAction } from '../ui/board';
import { Group, Sec, prose } from '../ui/kit';
import { Page, Quiet, Seg } from '../ui/page';
import { DecisionsGaps } from '../ui/skeletons';
import { NewDecision } from './Decisions';
import { InPlace, useNotebook } from './notebook-parts';

type Notes = ReturnType<typeof useNotebook>;
type Filter = 'all' | 'published' | 'noReason';

/** Where the part a revision is about stands: «publicada», «borrador». */
function stateWord(node: BranchNode): string {
  const at = node.status === 'published' ? 'published' : node.status === 'approved' || node.status === 'scheduled' ? 'approved' : 'draft';
  return es.calendar.states[at][node.level.gender ?? 'feminine'].toLocaleLowerCase('es');
}

interface RevisionRow {
  readonly entry: NotebookEntry;
  /** The part it is about, as a list names it; empty when it is about none. */
  readonly part: string;
  readonly meta: string;
  readonly published: boolean;
  readonly reason: string;
}

export function revisionRows(entries: readonly NotebookEntry[], nodes: readonly BranchNode[]): RevisionRow[] {
  return byPart(entries).map((entry) => {
    const node = nodes.find((found) => found.id === entry.about);
    return {
      entry,
      part: node ? partName(node, nodes) : (entry.aboutName ?? ''),
      published: node?.status === 'published',
      reason: wholeLine(entry),
      meta: [dayMonth(entry.date), node ? stateWord(node) : null].filter(Boolean).join(' · '),
    };
  });
}

/** The rows under the part they are about. */
function grouped(rows: readonly RevisionRow[]): { part: string; rows: RevisionRow[] }[] {
  const groups: { part: string; rows: RevisionRow[] }[] = [];
  for (const row of rows) {
    const last = groups.at(-1);
    if (last && last.part === row.part) last.rows.push(row);
    else groups.push({ part: row.part, rows: [row] });
  }
  return groups;
}

/** How the passage read and how it reads. */
function Both({ before, after }: { before: string; after: string }) {
  const p = usePalette();
  return (
    <View style={{ gap: 6, marginTop: 8 }}>
      <Text style={{ fontSize: 12, color: p.ink3 }}>{es.notebook.pages.before}</Text>
      <Text style={[prose(false), { fontSize: 16, lineHeight: 24, color: p.ink3, textDecorationLine: 'line-through' }]}>{before}</Text>
      <Text style={{ fontSize: 12, color: p.ink3 }}>{es.notebook.pages.after}</Text>
      <Text style={[prose(false), { fontSize: 16, lineHeight: 24, color: p.ink, backgroundColor: p.mossWash }]}>{after}</Text>
    </View>
  );
}

/** The reason, read, or written where it stands. */
function Reason({ notes, row }: { notes: Notes; row: RevisionRow }) {
  const p = usePalette();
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
    if (text !== entry.text) {
      const saved = notes.act(words.savedReason, (work) => notes.space!.editNotebookEntry(work, entry.id, entry.revision, JSON.stringify({ text: text.trim() })));
      if (!saved) return false;
    }
    leave();
    return true;
  };
  if (editing) return <InPlace testID="reason" label={words.why} placeholder={words.whyHint} value={text} onChange={setText} onSave={save} onCancel={leave} save={words.done} />;
  if (row.reason === '') return <TextAction label={words.writeWhy} testID={`why-${entry.id}`} onPress={begin} />;
  return (
    <>
      <Text style={{ fontSize: 15, lineHeight: 21, color: p.ink2 }}>{row.reason}</Text>
      <TextAction label={words.changeReason} testID={`why-${entry.id}`} onPress={begin} />
    </>
  );
}

function Revision({ notes, row, first, open, onToggle }: { notes: Notes; row: RevisionRow; first: boolean; open: boolean; onToggle: () => void }) {
  const p = usePalette();
  const { entry } = row;
  const words = es.notebook.pages;
  // «Convertir en decisión» writes it here: nothing is written down until she saves it.
  const [deciding, setDeciding] = useState(false);
  return (
    <View style={{ paddingVertical: 14, paddingHorizontal: 16 }}>
      {first ? null : <View style={{ position: 'absolute', top: 0, left: 16, right: 0, height: 1, backgroundColor: p.line }} />}
      <Pressable testID={`revision-${entry.id}`} accessibilityRole="button" accessibilityState={{ expanded: open }} onPress={onToggle} style={{ minHeight: 44 }}>
        <Text style={{ fontSize: 16, lineHeight: 22, fontWeight: '600', color: p.ink }}>{entry.title}</Text>
        <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{[row.meta, row.reason ? null : words.noReasonShort].filter(Boolean).join(' · ')}</Text>
      </Pressable>
      {open ? (
        <View style={{ marginTop: 4 }}>
          <Reason notes={notes} row={row} />
          {entry.before ? <Both before={entry.before} after={entry.after ?? ''} /> : null}
          <View style={{ flexDirection: 'row', flexWrap: 'wrap', columnGap: 18 }}>
            {entry.about && entry.after ? (
              <TextAction label={words.goTo} testID={`go-${entry.id}`} onPress={() => router.push({ pathname: '/escribir', params: { work: notes.work?.id ?? '', part: entry.about ?? '', title: row.part } })} />
            ) : null}
            <TextAction label={words.toDecision} testID={`to-decision-${entry.id}`} onPress={() => setDeciding(true)} />
          </View>
          {deciding ? <NewDecision notes={notes} open holdAs={`decision-from:${entry.id}`} initial={row.reason || entry.title} onOpen={() => setDeciding(true)} onClose={() => setDeciding(false)} /> : null}
        </View>
      ) : null}
    </View>
  );
}

export function Revisions() {
  const notes = useNotebook();
  const [filter, setFilter] = useState<Filter>('all');
  // A link may name the revision that is open.
  const linked = useLocalSearchParams<{ entry?: string }>().entry;
  const [open, setOpen] = useState<string | null>(linked ?? null);
  const { read, view } = notes;
  const rows = read.value && view ? revisionRows(notes.entries('revision'), view.nodes) : null;
  const passes = (row: RevisionRow, by: Filter) => by === 'all' || (by === 'published' ? row.published : row.reason === '');
  const tab = (value: Filter, words: string) => ({ value, label: fill(words, { count: String(rows?.filter((row) => passes(row, value)).length ?? 0) }) });
  const shown = rows?.filter((row) => passes(row, filter)) ?? [];
  return (
    <Page
      testID="revisions"
      title={notebook.revisions}
      back={{ label: notebook.back, onPress: () => router.navigate('/cuaderno') }}
      max={680}
      over={<NoticeBar notice={notes.notice} onDone={notes.hush} />}
    >
      {rows ? (
        <>
          {rows.length > 0 ? (
            <Seg
              options={[tab('all', es.notebook.pages.all), { value: 'published' as const, label: `${es.calendar.states.published[partWords(view?.types ?? []).gender]}s · ${rows.filter((row) => row.published).length}` }, tab('noReason', es.notebook.pages.noReason)]}
              value={filter}
              onChange={setFilter}
              label={es.notebook.sections.revision.name}
            />
          ) : null}
          {grouped(shown).map((group) => (
            <View key={`${group.part}-${group.rows[0]?.entry.id}`}>
              {group.part ? <Sec>{group.part}</Sec> : null}
              <Group>
                {group.rows.map((row, at) => (
                  <Revision key={row.entry.id} notes={notes} row={row} first={at === 0} open={open === row.entry.id} onToggle={() => setOpen(open === row.entry.id ? null : row.entry.id)} />
                ))}
              </Group>
            </View>
          ))}
          {rows.length === 0 ? <Quiet>{es.notebook.sections.revision.empty}</Quiet> : shown.length === 0 ? <Quiet>{es.notebook.pages.nothing}</Quiet> : null}
        </>
      ) : read.failed ? (
        <Quiet>{notebook.failed}</Quiet>
      ) : (
        <DecisionsGaps />
      )}
    </Page>
  );
}
