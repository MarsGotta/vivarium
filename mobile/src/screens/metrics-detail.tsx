// What she touched on «La historia», opened in place: a part's place in a root, a root's way through the text, a part, the sentences
// that name it, where it may come back, or who a shared name is. A touch never leaves the page; only «Abrir…» does.
import { router } from 'expo-router';
import { useState } from 'react';
import { Pressable, Text, View } from 'react-native';
import { es, fill } from '@ui/copy/es';
import { around, cellLevel, marked, namesIn, partStatus, routeOf, seenIn, timesShort, type PartWords, type Picked } from '@ui/rules/metrics-board';
import { plannedDay } from '@ui/rules/planned';
import type { AsideChange, BoardColumn, BoardRow, MetricsBoard, RootMentions } from '@engine/bindings';

import { lastSeen } from '../model/metrics';
import { useRead } from '../lib/use-read';
import { useWork } from '../lib/use-work';
import { usePalette, type Palette } from '../theme/palette';
import { BoardDetail, Fact, Summary, TextAction, useWide, type Passing } from '../ui/board';
import { Btn, Sec, prose } from '../ui/kit';

export interface StoryPorts {
  readonly board: MetricsBoard;
  readonly words: PartWords;
  /** The outline's sentence about each part. */
  readonly notes: ReadonlyMap<string, string>;
  readonly pick: (picked: Picked | null) => void;
  /** Sets something aside, or takes it up again; false when it could not be kept. */
  readonly setAside: (change: AsideChange) => boolean;
  /** Notes a decision in the notebook about a part, or about none. */
  readonly note: (title: string, about: string | null) => boolean;
  readonly say: (notice: Passing) => void;
}

/** Where a part's text opens. */
export function goPart(work: string, id: string, title: string): void {
  router.push({ pathname: '/escribir', params: { work, part: id, title } });
}

function openRoot(work: string, root: string): void {
  router.push({ pathname: '/raiz', params: { work, root } });
}

/** The colour of a square: nothing, then little, some and much. */
export function cellColour(p: Palette, level: 0 | 1 | 2 | 3): string {
  return [p.sunk, p.moss4, p.moss3, p.moss][level] ?? p.sunk;
}

function Sentence({ sentence, names, meta, onPress, testID }: { sentence: string; names: readonly string[]; meta: string; onPress: () => void; testID: string }) {
  const p = usePalette();
  return (
    <Pressable testID={testID} accessibilityRole="button" accessibilityLabel={[sentence, meta].filter(Boolean).join(', ')} onPress={onPress} style={{ paddingVertical: 10, borderTopWidth: 1, borderTopColor: p.line }}>
      <Text style={[prose(false), { fontSize: 16, lineHeight: 25, color: p.ink }]}>
        {marked(sentence, names).map((piece, at) => (
          <Text key={at} style={piece.mark ? { backgroundColor: p.mossTint, color: p.mossInk } : undefined}>
            {piece.text}
          </Text>
        ))}
      </Text>
      <Text style={{ marginTop: 2, fontSize: 13, color: p.ink3 }}>{meta}</Text>
    </Pressable>
  );
}

/** The strip of a root over every written part; a draft is only outlined. */
export function Strip({ board, row, height = 16 }: { board: MetricsBoard; row: BoardRow; height?: number }) {
  const p = usePalette();
  return (
    <View style={{ flex: 1, flexDirection: 'row', gap: 2 }}>
      {board.columns.map((column, at) => (
        <Square key={column.part.id} count={row.counts[at] ?? 0} draft={column.status !== 'published'} height={height} palette={p} />
      ))}
    </View>
  );
}

function Square({ count, draft, height, palette }: { count: number; draft: boolean; height: number; palette: Palette }) {
  const level = cellLevel(count);
  const outlined = draft && level > 0;
  return (
    <View
      style={{
        flex: 1,
        height,
        borderRadius: 3,
        backgroundColor: outlined ? 'transparent' : cellColour(palette, level),
        borderWidth: outlined ? 1.5 : 0,
        borderColor: level === 3 ? palette.moss : palette.moss3,
      }}
    />
  );
}

interface Chosen {
  readonly ports: StoryPorts;
  readonly row: BoardRow;
  readonly column: BoardColumn;
  readonly at: number;
}

function Route({ ports, row }: { ports: StoryPorts; row: BoardRow }) {
  const p = usePalette();
  const wide = useWide();
  const { work } = useWork();
  const { board, words, notes } = ports;
  const way = routeOf(board, row, words);
  const places = seenIn(row).slice(-3).reverse();
  return (
    <BoardDetail testID="metrics-detail" over={wide ? es.board.route : `${es.board.appearsIn} ${way.appears}`} title={row.name} onClose={() => ports.pick(null)}>
      <Text testID="route-lead" style={[prose(false), { marginBottom: 12, fontSize: 18, lineHeight: 27, color: p.ink2 }]}>{way.lead}</Text>
      {wide ? <Fact name={es.board.appearsIn} value={way.appears} /> : <View style={{ flexDirection: 'row', marginBottom: 14 }}><Strip board={board} row={row} height={26} /></View>}
      <Fact name={es.board.first} value={way.first} />
      <Fact name={es.board.last} value={way.last} />
      <Fact name={es.board.longest} value={way.longest} />
      <Sec>{lastSeen(words)}</Sec>
      {places.map((at) => {
        const column = board.columns[at];
        if (!column) return null;
        const times = timesShort(row.counts[at] ?? 0);
        return (
          <Pressable
            key={column.part.id}
            testID={`route-part-${column.part.id}`}
            accessibilityRole="button"
            accessibilityLabel={`${column.part.name}, ${times}`}
            onPress={() => ports.pick({ kind: 'cell', root: row.id, part: column.part.id })}
            style={{ paddingVertical: 10, borderTopWidth: 1, borderTopColor: p.line, minHeight: 44 }}
          >
            <View style={{ flexDirection: 'row', justifyContent: 'space-between', gap: 8 }}>
              <Text style={{ flexShrink: 1, fontSize: 16, fontWeight: '600', color: p.ink }}>{column.part.name}</Text>
              <Text style={{ fontSize: 14, color: p.ink3 }}>{times}</Text>
            </View>
            {notes.get(column.part.id) ? <Text style={{ fontSize: 15, lineHeight: 21, color: p.ink2 }}>{notes.get(column.part.id)}</Text> : null}
          </Pressable>
        );
      })}
      <View style={{ gap: 8, marginTop: 12 }}>
        <Btn wide variant="secondary" label={es.board.decide} onPress={() => ports.pick({ kind: 'decide', root: row.id })} testID="route-decide" />
        <Btn wide variant="quiet" label={es.board.openRoot} onPress={() => openRoot(work?.id ?? '', row.id)} testID="route-root" />
      </View>
    </BoardDetail>
  );
}

function Cell({ ports, row, column, at }: Chosen) {
  const wide = useWide();
  const { work } = useWork();
  const { board, words, notes } = ports;
  const count = row.counts[at] ?? 0;
  const near = around(board, row, at);
  const read = fill(count ? es.board.readPhrases : es.board.open, { place: column.part.place });
  return (
    <BoardDetail testID="metrics-detail" over={row.name} title={column.part.name} onClose={() => ports.pick(null)}>
      <Summary>{notes.get(column.part.id) ?? ''}</Summary>
      <Fact name={es.board.here} value={timesShort(count)} />
      <Fact name={es.board.before} value={near.before} />
      <Fact name={es.board.after} value={near.after} />
      <Fact name={es.board.state} value={partStatus(column.status, words.gender)} />
      {wide ? null : <Fact name={es.board.appear} value={namesIn(board, at, false).join(', ') || es.board.nothing} />}
      <View style={{ gap: 8, marginTop: 12 }}>
        <Btn
          wide
          variant="secondary"
          label={read}
          onPress={() => (count ? ports.pick({ kind: 'phrases', root: row.id, part: column.part.id }) : goPart(work?.id ?? '', column.part.id, column.part.name))}
          testID="cell-read"
        />
        <Btn wide variant="quiet" label={es.board.openRoot} onPress={() => openRoot(work?.id ?? '', row.id)} testID="cell-root" />
      </View>
    </BoardDetail>
  );
}

function Column({ ports, column, at }: { ports: StoryPorts; column: BoardColumn; at: number }) {
  const { work } = useWork();
  const { board, words, notes } = ports;
  let seen = 0;
  const group = board.groups.find((found) => (seen += found.columns) > at)?.label ?? '';
  return (
    <BoardDetail testID="metrics-detail" over={group} title={column.part.name} onClose={() => ports.pick(null)}>
      <Summary>{notes.get(column.part.id) ?? ''}</Summary>
      <Fact name={es.board.appear} value={namesIn(board, at, false).join(', ') || es.board.nothing} />
      <Fact name={es.board.reading} value={fill(es.board.minutes, { count: String(column.minutes) })} />
      <Fact name={es.board.state} value={partStatus(column.status, words.gender)} />
      <View style={{ gap: 8, marginTop: 12 }}>
        <Btn wide variant="secondary" label={fill(es.board.open, { place: column.part.place })} onPress={() => goPart(work?.id ?? '', column.part.id, column.part.name)} testID="column-open" />
        <Btn wide variant="quiet" label={es.board.outline} onPress={() => router.push({ pathname: '/documento', params: { doc: 'outline', work: work?.id ?? '' } })} testID="column-outline" />
      </View>
    </BoardDetail>
  );
}

function Phrases({ ports, row, column, at }: Chosen) {
  const { space, work } = useWork();
  const read = useRead<RootMentions>(space && work ? () => JSON.parse(space.rootMentions(work.id, row.id)) as RootMentions : null, [space, work?.id, row.id]);
  const count = row.counts[at] ?? 0;
  const paragraph = (block: number): string => {
    const found = column.paragraphs.findIndex((one) => one.block === block);
    return found < 0 ? '' : fill(es.board.paragraph, { n: String(found + 1) });
  };
  const rows = (read.value?.rows ?? []).filter((found) => found.branchId === column.part.id).sort((a, b) => a.paragraph - b.paragraph || a.start - b.start);
  return (
    <BoardDetail
      testID="metrics-detail"
      over={fill(es.board.phrasesOver, { name: row.name, place: column.part.place })}
      title={count === 1 ? es.board.appearsOnce : fill(es.board.appearsMany, { count: String(count) })}
      onClose={() => ports.pick(null)}
    >
      {rows.map((found) => (
        <Sentence
          key={`${found.paragraph}:${found.start}`}
          testID={`phrase-${found.paragraph}-${found.start}`}
          sentence={found.sentence}
          names={row.names}
          meta={paragraph(found.paragraph)}
          onPress={() => goPart(work?.id ?? '', column.part.id, column.part.name)}
        />
      ))}
      {read.failed ? <Text>{es.metrics.unavailable}</Text> : null}
    </BoardDetail>
  );
}

function Way({ label, hint, onPress, testID }: { label: string; hint?: string; onPress: () => void; testID: string }) {
  const p = usePalette();
  return (
    <Pressable testID={testID} accessibilityRole="button" accessibilityLabel={[label, hint].filter(Boolean).join(', ')} onPress={onPress} style={{ minHeight: 44, flexDirection: 'row', alignItems: 'center', gap: 12, borderTopWidth: 1, borderTopColor: p.line }}>
      <Text style={{ flex: 1, fontSize: 16, color: p.ink }}>{label}</Text>
      {hint ? <Text style={{ fontSize: 14, color: p.ink3 }}>{hint}</Text> : null}
    </Pressable>
  );
}

/** «Decidir dónde vuelve»: a part still to be written, noted as a decision of the notebook about it. */
function Decide({ ports, row }: { ports: StoryPorts; row: BoardRow }) {
  const p = usePalette();
  const [failed, setFailed] = useState(false);
  const back = () => ports.pick({ kind: 'route', root: row.id });
  const noted = (title: string, about: string | null): boolean => {
    const written = ports.note(title, about);
    setFailed(!written);
    if (!written) return false;
    ports.say({ text: title });
    back();
    return true;
  };
  // She will not bring it back: it is noted, and the question about it is set aside.
  const never = () => {
    if (!noted(fill(es.board.noteGone, { name: row.name }), null)) return;
    const asked = ports.board.questions.find((question) => question.kind !== 'apart' && question.roots[0]?.id === row.id);
    if (asked) ports.setAside({ kind: 'question', key: asked.key, fact: asked.fact });
  };
  return (
    <BoardDetail testID="metrics-detail" title={fill(es.board.decideTitle, { name: row.name })} onClose={() => ports.pick(null)}>
      {ports.board.unwritten.slice(0, 4).map((part) => (
        <Way key={part.id} testID={`decide-${part.id}`} label={part.name} hint={part.planned ? plannedDay(part.planned) : es.board.noDate} onPress={() => noted(fill(es.board.noteBack, { name: row.name, place: part.place }), part.id)} />
      ))}
      <Way testID="decide-never" label={es.board.comesBack} hint={es.board.asDecision} onPress={never} />
      <Way testID="decide-unknown" label={es.board.dontKnow} onPress={back} />
      {failed ? <Text accessibilityRole="alert" style={{ marginTop: 8, fontSize: 14, color: p.ink }}>{es.board.failed}</Text> : null}
    </BoardDetail>
  );
}

function Shared({ ports, name }: { ports: StoryPorts; name: string }) {
  const { work } = useWork();
  const shared = ports.board.sharedNames.find((found) => found.key === name);
  if (!shared) return null;
  return (
    <BoardDetail testID="metrics-detail" over={es.board.touch.sharedOver} title={shared.name} onClose={() => ports.pick(null)}>
      {shared.mentions.map((found, at) => (
        <Sentence
          key={at}
          testID={`shared-${at}`}
          sentence={found.sentence}
          names={[shared.name]}
          meta={`${found.place} · ${fill(es.board.paragraph, { n: String(found.paragraph) })}`}
          onPress={() => goPart(work?.id ?? '', found.partId, found.place)}
        />
      ))}
    </BoardDetail>
  );
}

/** The detail of what was picked, or nothing. A pick that the board no longer holds shows nothing. */
export function StoryDetail({ ports, picked }: { ports: StoryPorts; picked: Picked | null }) {
  if (!picked) return null;
  if (picked.kind === 'shared') return <Shared ports={ports} name={picked.name} />;
  const { board } = ports;
  const at = 'part' in picked ? board.columns.findIndex((column) => column.part.id === picked.part) : -1;
  const column = board.columns[at];
  if (picked.kind === 'column') return column ? <Column ports={ports} column={column} at={at} /> : null;
  const row = board.rows.find((found) => found.id === picked.root);
  if (!row) return null;
  if (picked.kind === 'route') return <Route ports={ports} row={row} />;
  if (picked.kind === 'decide') return <Decide ports={ports} row={row} />;
  if (!column) return null;
  return picked.kind === 'cell' ? <Cell ports={ports} row={row} column={column} at={at} /> : <Phrases ports={ports} row={row} column={column} at={at} />;
}
