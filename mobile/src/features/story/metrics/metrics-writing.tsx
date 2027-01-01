// «La escritura» (P13, `iPhoneMetricasOficio`, `iPadMetricasOficio`): of one part with text, its pace paragraph by paragraph, how
// much is spoken and what repeats. Counted by code and never scored.
import { useState, type ReactNode } from 'react';
import { Pressable, Text, View } from 'react-native';
import { es, fill } from '@ui/copy/es';
import { aboutPace, barHeight, everyWord, latestWord, partStatus, smallBar, talkLine, usualShare, type PartWords } from '@ui/rules/story/metrics-board';
import type { AsideChange, BoardColumn, MetricsBoard } from '@engine/bindings';

import { openPart } from '../../../space/routes';
import { anotherPart } from '../../../space/words';
import { usePalette } from '../../../theme/palette';
import { Chip, TextAction, useWide } from '../../../ui/board';
import { Icon } from '../../../ui/Icon';
import { Btn, Sec, prose } from '../../../ui/kit';

/** How many of the latest parts the iPad's list shows before «Ver todas». */
const LATEST = 5;

export interface WritingPorts {
  readonly work: string;
  readonly board: MetricsBoard;
  readonly words: PartWords;
  readonly notes: ReadonlyMap<string, string>;
  readonly setAside: (change: AsideChange) => boolean;
  /** The work writes dialogue; where it does not, its long sentences are shown instead. */
  readonly talks?: boolean;
}

export interface Chosen {
  readonly part: string | null;
  readonly word: string | null;
  readonly bar: number | null;
}

/** The part «La escritura» shows: the one she chose, or the last one with text. */
export function columnOf(board: MetricsBoard, part: string | null): BoardColumn | null {
  return board.columns.find((column) => column.part.id === part) ?? board.columns.at(-1) ?? null;
}

function lineOf(column: BoardColumn, words: PartWords): string {
  const state = partStatus(column.status, words.gender).toLocaleLowerCase('es');
  return [fill(es.board.minutes, { count: String(column.minutes) }), state].filter(Boolean).join(' · ');
}

function SmallBars({ column }: { column: BoardColumn }) {
  const p = usePalette();
  return (
    <View accessibilityElementsHidden style={{ height: 22, flexDirection: 'row', alignItems: 'flex-end', gap: 1, marginVertical: 4 }}>
      {column.paragraphs.map((paragraph, at) => (
        <View key={at} style={{ flex: 1, maxWidth: 6, height: `${smallBar(paragraph.words)}%`, borderRadius: 1, backgroundColor: p.moss3 }} />
      ))}
    </View>
  );
}

/** The parts with text, the last first, each with its reading time and its rhythm in small. */
export function Parts({ board, words, chosen, every, onEvery, onChoose }: { board: MetricsBoard; words: PartWords; chosen: string | null; every: boolean; onEvery?: () => void; onChoose: (part: string) => void }) {
  const p = usePalette();
  const latest = [...board.columns].reverse();
  const listed = every ? latest : latest.slice(0, LATEST);
  return (
    <>
      {listed.map((column) => (
        <Pressable
          key={column.part.id}
          testID={`part-${column.part.id}`}
          accessibilityRole="button"
          accessibilityState={{ selected: chosen === column.part.id }}
          accessibilityLabel={`${column.part.name}, ${lineOf(column, words)}`}
          onPress={() => onChoose(column.part.id)}
          style={{ paddingVertical: 8, paddingHorizontal: 10, borderRadius: 10, minHeight: 44, backgroundColor: chosen === column.part.id ? p.mossTint : 'transparent' }}
        >
          <Text style={{ fontSize: 15, fontWeight: '600', color: p.ink }}>{column.part.place}</Text>
          <SmallBars column={column} />
          <Text style={{ fontSize: 12, color: p.ink3 }}>{lineOf(column, words)}</Text>
        </Pressable>
      ))}
      {!every && onEvery && board.columns.length > LATEST ? <TextAction label={fill(es.board.everyPart, { all: everyWord(words) })} onPress={onEvery} testID="every-part" /> : null}
    </>
  );
}

export const partsTitle = (words: PartWords): string => fill(es.board.latest, { latest: latestWord(words), plural: words.plural });

/** The iPhone's head of the page: the part, and the way to the others. */
function PartHead({ ports, column, chosen, onChoose }: { ports: WritingPorts; column: BoardColumn; chosen: string | null; onChoose: (part: string) => void }) {
  const p = usePalette();
  const [open, setOpen] = useState(false);
  const note = ports.notes.get(column.part.id);
  const other = anotherPart(ports.words);
  return (
    <>
      <Pressable
        testID="choose-part"
        accessibilityRole="button"
        accessibilityLabel={`${column.part.place}, ${other}`}
        onPress={() => setOpen(!open)}
        style={{ borderRadius: 12, backgroundColor: p.raised, paddingVertical: 11, paddingHorizontal: 16 }}
      >
        <View style={{ flexDirection: 'row', alignItems: 'center', gap: 8 }}>
          <Text style={{ flex: 1, fontSize: 17, lineHeight: 22, fontWeight: '600', color: p.ink }}>{column.part.place}</Text>
          <Text style={{ fontSize: 14, color: p.ink3 }}>{other}</Text>
          <Icon name="chevrons-up-down" size={14} color={p.ink3} />
        </View>
        {note ? <Text style={{ marginTop: 2, fontSize: 14, lineHeight: 20, color: p.ink3 }}>{note}</Text> : null}
      </Pressable>
      {open ? (
        <View style={{ marginTop: 6, borderRadius: 12, backgroundColor: p.raised, padding: 6 }} testID="parts-list">
          <Parts board={ports.board} words={ports.words} chosen={chosen ?? column.part.id} every onChoose={(part) => { setOpen(false); onChoose(part); }} />
        </View>
      ) : null}
    </>
  );
}

function Panel({ children }: { children: ReactNode }) {
  const p = usePalette();
  const wide = useWide();
  return <View style={wide ? undefined : { borderRadius: 12, backgroundColor: p.raised, paddingHorizontal: 12, paddingVertical: 14 }}>{children}</View>;
}

function Title({ children, aside }: { children: string; aside?: string }) {
  const p = usePalette();
  const wide = useWide();
  if (!wide) return <Sec>{children}</Sec>;
  return (
    <View style={{ flexDirection: 'row', alignItems: 'baseline', gap: 10, marginTop: 20, marginBottom: 4 }}>
      <Text accessibilityRole="header" style={{ fontSize: 17, fontWeight: '600', color: p.ink }}>{children}</Text>
      {aside ? <Text style={{ fontSize: 13, color: p.ink3 }}>{aside}</Text> : null}
    </View>
  );
}

function Pace({ ports, column, chosen, onBar }: { ports: WritingPorts; column: BoardColumn; chosen: Chosen; onBar: (bar: number) => void }) {
  const p = usePalette();
  const [failed, setFailed] = useState(false);
  const falls = new Set(column.words.find((used) => used.word === chosen.word)?.paragraphs ?? []);
  const run = column.level[0];
  const note = !run ? es.board.varied : column.levelKept ? es.board.levelKept : fill(es.board.level, { first: String(run.first + 1), last: String(run.last + 1) });
  const flat = (at: number) => !column.levelKept && column.level.some((found) => at >= found.first && at <= found.last);
  const pointed = chosen.bar === null ? undefined : column.paragraphs[chosen.bar];
  const count = column.paragraphs.length;
  const counted = count === 1 ? es.board.paragraphOne : fill(es.board.paragraphs, { count: String(count) });
  const go = () => openPart(ports.work, column.part.id, column.part.name);
  return (
    <>
      <Title aside={counted}>{es.board.paceTitle}</Title>
      <Text style={{ marginHorizontal: 4, marginBottom: 6, fontSize: 14, lineHeight: 20, color: p.ink2 }}>
        {es.board.paceIntro}
        <Text style={{ fontWeight: '600' }}>{es.board.high}</Text>
        {es.board.paceHigh}
        <Text style={{ fontWeight: '600' }}>{es.board.low}</Text>
        {es.board.paceLow}
      </Text>
      <Panel>
        <View testID="pace" style={{ height: 128, flexDirection: 'row', alignItems: 'flex-end', gap: 3, borderBottomWidth: 1, borderBottomColor: p.line2 }}>
          {column.paragraphs.map((paragraph, at) => (
            <Pressable
              key={at}
              testID={`bar-${at}`}
              accessibilityRole="button"
              accessibilityLabel={fill(es.board.barLabel, { n: String(at + 1), count: String(paragraph.words) })}
              accessibilityState={{ selected: chosen.bar === at || falls.has(at) }}
              onPress={() => onBar(at)}
              style={{ flex: 1, height: 128, justifyContent: 'flex-end' }}
            >
              <View
                testID={flat(at) ? `flat-${at}` : undefined}
                style={{ height: barHeight(paragraph.words), borderTopLeftRadius: 3, borderTopRightRadius: 3, backgroundColor: falls.has(at) || chosen.bar === at ? p.moss : flat(at) ? p.hilo[1] : p.moss3 }}
              />
            </Pressable>
          ))}
        </View>
        {pointed ? (
          <View testID="pointed" style={{ marginTop: 10 }}>
            <Text style={{ fontSize: 15, lineHeight: 21, color: p.ink }}>{`${fill(es.board.paragraphName, { n: String((chosen.bar ?? 0) + 1) })}. ${aboutPace(pointed.words)}`}</Text>
            <Text numberOfLines={2} style={[prose(false), { fontSize: 15, lineHeight: 23, color: p.ink2 }]}>{pointed.opening}</Text>
          </View>
        ) : null}
        <Text testID="pace-note" style={{ marginTop: 10, minHeight: 42, fontSize: 15, lineHeight: 21, color: p.ink }}>{note}</Text>
        {pointed || (run && !column.levelKept) ? (
          <View style={{ flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', gap: 10, marginTop: 6 }}>
            <Btn small variant="secondary" label={es.board.goParagraph} onPress={go} testID="go-paragraph" />
            {run && !column.levelKept ? <Btn small variant="quiet" label={es.board.onPurpose} onPress={() => setFailed(!ports.setAside({ kind: 'level', part: column.part.id, on: true }))} testID="on-purpose" /> : null}
          </View>
        ) : null}
        {failed ? <Text accessibilityRole="alert" style={{ fontSize: 14, color: p.ink }}>{es.board.failed}</Text> : null}
      </Panel>
    </>
  );
}

/** «¿Qué frases cuesta seguir?»: the paragraphs with a sentence of more than forty words. */
function Long({ ports, column }: { ports: WritingPorts; column: BoardColumn }) {
  const p = usePalette();
  const hard = column.paragraphs.flatMap((paragraph, at) => (paragraph.long ? [{ at, opening: paragraph.opening }] : []));
  return (
    <>
      <Title>{es.board.longTitle}</Title>
      <Panel>
        <Text style={{ marginBottom: 8, fontSize: 13, color: p.ink3 }}>{es.board.longHint}</Text>
        {hard.length ? null : <Text style={{ fontSize: 15, color: p.ink2 }}>{es.board.noLong}</Text>}
        {hard.map((found) => (
          <View key={found.at} testID={`long-${found.at}`} style={{ marginTop: 6, gap: 2 }}>
            <TextAction label={fill(es.board.paragraphName, { n: String(found.at + 1) })} onPress={() => openPart(ports.work, column.part.id, column.part.name)} />
            <Text numberOfLines={2} style={[prose(false), { fontSize: 15, lineHeight: 23, color: p.ink2 }]}>{found.opening}</Text>
          </View>
        ))}
      </Panel>
    </>
  );
}

function Talk({ ports, column }: { ports: WritingPorts; column: BoardColumn }) {
  const p = usePalette();
  const share = String(column.spokenShare);
  return (
    <>
      <Title>{es.board.talkTitle}</Title>
      <Panel>
        <Text style={{ marginBottom: 8, fontSize: 13, color: p.ink3 }}>{es.board.talkHint}</Text>
        <View accessible accessibilityRole="image" accessibilityLabel={fill(es.board.talkLabel, { share })} style={{ flexDirection: 'row', gap: 2 }}>
          {column.paragraphs.map((paragraph, at) => (
            <View key={at} style={{ flex: 1, height: 16, borderRadius: 3, backgroundColor: paragraph.spoken ? p.moss : p.sunk }} />
          ))}
        </View>
        <Text testID="talk-line" style={{ marginTop: 10, fontSize: 15, lineHeight: 21, color: p.ink }}>
          <Text style={{ fontWeight: '600' }}>{fill(es.board.share, { share })}</Text>
          {talkLine(column, usualShare(ports.board.columns))}
        </Text>
      </Panel>
    </>
  );
}

function Repeated({ ports, column, chosen, onWord }: { ports: WritingPorts; column: BoardColumn; chosen: Chosen; onWord: (word: string) => void }) {
  const p = usePalette();
  const [failed, setFailed] = useState(false);
  const picked = column.words.find((used) => used.word === chosen.word);
  return (
    <>
      <Title>{es.board.repeatTitle}</Title>
      <Text style={{ marginHorizontal: 4, marginBottom: 8, fontSize: 13, lineHeight: 18, color: p.ink3 }}>{es.board.touch.repeatHint}</Text>
      <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 8 }}>
        {column.words.map((used) => (
          <Chip key={used.word} testID={`word-${used.word}`} label={fill(es.board.chip, { word: used.word, count: String(used.count) })} on={chosen.word === used.word} onPress={() => onWord(used.word)} />
        ))}
        {column.words.length === 0 ? <Text style={{ fontSize: 14, color: p.ink3 }}>{es.board.nothingRepeated}</Text> : null}
      </View>
      {picked ? (
        <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 10, marginTop: 10 }}>
          <Btn small variant="secondary" label={es.board.seeInText} onPress={() => openPart(ports.work, column.part.id, column.part.name)} testID="see-word" />
          <Btn small variant="quiet" label={es.board.stopCounting} onPress={() => setFailed(!ports.setAside({ kind: 'word', word: picked.word, on: true }))} testID="stop-counting" />
        </View>
      ) : null}
      {failed ? <Text accessibilityRole="alert" style={{ fontSize: 14, color: p.ink }}>{es.board.failed}</Text> : null}
    </>
  );
}

export function Writing({ ports, chosen, onChosen, tabs, unread }: { ports: WritingPorts; chosen: Chosen; onChosen: (next: Chosen) => void; tabs: ReactNode; unread: ReactNode }) {
  const p = usePalette();
  const wide = useWide();
  const column = columnOf(ports.board, chosen.part);
  if (!column) return null;
  const choose = (part: string) => onChosen({ part, word: null, bar: null });
  const note = ports.notes.get(column.part.id);
  return (
    <>
      {wide ? (
        <View style={{ flexDirection: 'row', alignItems: 'flex-start', gap: 16, paddingTop: 8 }}>
          <View style={{ flex: 1 }}>
            <Text accessibilityRole="header" style={[prose(true, 28), { fontSize: 28, lineHeight: 36, color: p.ink }]}>{fill(es.board.writingTitle, { place: column.part.place })}</Text>
            {note ? <Text style={{ fontSize: 14, lineHeight: 22, color: p.ink2 }}>{note}</Text> : null}
          </View>
          {tabs}
        </View>
      ) : tabs}
      {unread}
      {wide ? null : <PartHead ports={ports} column={column} chosen={chosen.part} onChoose={choose} />}
      <Pace key={column.part.id} ports={ports} column={column} chosen={chosen} onBar={(bar) => onChosen({ ...chosen, bar: chosen.bar === bar ? null : bar, word: null })} />
      <View style={wide ? { flexDirection: 'row', gap: 32 } : undefined}>
        <View style={wide ? { flex: 1 } : undefined}>
          {ports.talks === false ? <Long ports={ports} column={column} /> : <Talk ports={ports} column={column} />}
        </View>
        <View style={wide ? { flex: 1 } : undefined}>
          <Repeated ports={ports} column={column} chosen={chosen} onWord={(word) => onChosen({ ...chosen, bar: null, word: chosen.word === word ? null : word })} />
        </View>
      </View>
    </>
  );
}
