// «La historia» (P13, `iPhoneMetricas`, `iPadMetricas`): the questions the text raises, in whole sentences, and who appears in each
// written part. The iPhone draws a strip for each root; the iPad the grid with its parts, its types and how to read it.
import { useState, type ReactNode } from 'react';
import { Pressable, ScrollView, Text, View, useWindowDimensions } from 'react-native';
import { es, fill } from '@ui/copy/es';
import { asideLabel, cellLevel, fewNote, presentLine, questionText, timesLine, oneOf, type Picked } from '@ui/rules/story/metrics-board';
import type { BoardRow, MetricType, MetricsBoard, Question, SharedName } from '@engine/bindings';

import { seeNamed, useEarlyLines } from '../discoveries/named-early';
import { SidePanel } from '../../../ui/frame';
import { usePanelPlacement } from '../../../ui/side';
import { cellsNote } from './metrics-model';
import { phoneMetrics } from '../../../copy/copy';
import { usePalette } from '../../../theme/palette';
import { Chip, TextAction, useWide } from '../../../ui/board';
import { Icon } from '../../../ui/Icon';
import { Sec, prose } from '../../../ui/kit';
import { cellColour, Strip, type StoryPorts } from './metrics-detail';

const ROOT_ICONS: readonly string[] = ['user', 'map-pin', 'spool', 'package', 'key-round', 'flag', 'file-text'];
const iconOf = (name: string | null): string => (name && ROOT_ICONS.includes(name) ? name : 'file-text');

/** A raised sheet with a hairline ring, for what is asked. */
function Card({ children, testID }: { children: ReactNode; testID: string }) {
  const p = usePalette();
  return (
    <View testID={testID} style={{ borderRadius: 12, borderWidth: 1, borderColor: p.line, backgroundColor: p.raised, overflow: 'hidden' }}>
      {children}
    </View>
  );
}

function SharedCard({ shared, ports }: { shared: SharedName; ports: StoryPorts }) {
  const p = usePalette();
  const [failed, setFailed] = useState(false);
  const how = shared.roots.length === 2 ? es.board.two : es.board.several;
  const count = shared.mentions.length;
  return (
    <View style={{ marginBottom: 12 }}>
      <Card testID={`shared-name-${shared.key}`}>
        <View style={{ paddingHorizontal: 16, paddingVertical: 12 }}>
          <Text accessibilityRole="header" style={{ fontSize: 16, lineHeight: 22, fontWeight: '600', color: p.ink }}>
            {fill(shared.people ? es.board.sharedPeople : es.board.sharedRoots, { name: shared.name, how })}
          </Text>
          <Text style={{ fontSize: 15, lineHeight: 21, color: p.ink2 }}>{count === 1 ? es.board.sharedOne : fill(es.board.sharedMany, { count: String(count) })}</Text>
          {shared.roots.map((root) => (
            <View key={root.id} style={{ flexDirection: 'row', alignItems: 'center', gap: 12 }}>
              <Text style={{ flex: 1, fontSize: 16, color: p.ink }}>{root.name}</Text>
              <TextAction
                label={es.board.itIs}
                accessibilityLabel={`${es.board.itIs}, ${root.name}`}
                testID={`it-is-${root.id}`}
                onPress={() => setFailed(!ports.setAside({ kind: 'name', name: shared.key, root: root.id }))}
              />
            </View>
          ))}
          <TextAction
            label={count === 1 ? es.board.seeOne : fill(es.board.seeMany, { count: String(count) })}
            testID={`see-shared-${shared.key}`}
            onPress={() => ports.pick({ kind: 'shared', name: shared.key })}
          />
          {failed ? <Text accessibilityRole="alert" style={{ fontSize: 14, color: p.ink }}>{es.board.failed}</Text> : null}
        </View>
      </Card>
    </View>
  );
}

/** One thing to look at: the sentence, with «Verlo» and «Está bien así». */
function AskedRow({ said, first, beside, onSee, onFine, ids }: { beside: boolean; said: { subject: string; rest: string }; first: boolean; onSee: () => void; onFine: () => void; ids: { row: string; see: string; fine: string } }) {
  const p = usePalette();
  const sentence = `${said.subject}${said.rest}`;
  return (
    <View testID={ids.row} style={{ paddingHorizontal: 16, paddingTop: 12, paddingBottom: beside ? 12 : 6, borderTopWidth: first ? 0 : 1, borderTopColor: p.line, flexDirection: beside ? 'row' : 'column', alignItems: beside ? 'center' : 'stretch', gap: beside ? 18 : 0 }}>
      <Text style={{ flex: beside ? 1 : undefined, fontSize: 16, lineHeight: 22, color: p.ink }}>
        <Text style={{ fontWeight: '600' }}>{said.subject}</Text>
        {said.rest}
      </Text>
      {/* At the largest text the two answers do not fit side by side. */}
      <View style={{ flexDirection: 'row', flexWrap: 'wrap', columnGap: 18 }}>
        <TextAction label={es.board.see} accessibilityLabel={`${es.board.see}: ${sentence}`} onPress={onSee} testID={ids.see} />
        <TextAction label={es.board.fine} accessibilityLabel={`${es.board.fine}: ${sentence}`} onPress={onFine} testID={ids.fine} />
      </View>
    </View>
  );
}

/** «Está bien así» of a question, which can be undone, and whether it could be kept. */
function useFine(ports: StoryPorts) {
  const [failed, setFailed] = useState(false);
  const fine = (question: Question) => {
    const kept = ports.setAside({ kind: 'question', key: question.key, fact: question.fact });
    setFailed(!kept);
    if (kept) ports.say({ text: es.board.told, action: es.board.undo, act: () => setFailed(!ports.setAside({ kind: 'showQuestion', key: question.key })) });
  };
  return { failed, fine, showAll: () => setFailed(!ports.setAside({ kind: 'showQuestions' })) };
}

/** What is named before it is explained (E160), then the questions of the text, all in one card. */
function Asked({ work, story, ports, onSee }: { work: string; story: boolean; ports: StoryPorts; onSee: (question: Question) => void }) {
  const p = usePalette();
  const { board, words } = ports;
  // Beside the sentence on the iPad of a story; under it on the iPhone and in a guide (iPadLibreMetricas).
  const beside = useWide() && story;
  const early = useEarlyLines(work, null, board);
  const { failed, fine, showAll } = useFine(ports);
  const few = fewNote(board.columns.length, words) !== null;
  const nothing = board.questions.length === 0 && early.lines.length === 0;
  if (nothing && !board.setAside && few) return null;
  return (
    <Card testID="asked">
      {early.lines.map((line, at) => (
        <AskedRow key={line.look.key} beside={beside} said={{ subject: line.name, rest: line.rest }} first={at === 0} onSee={() => seeNamed(work, line)} onFine={() => early.fine(line.look)} ids={{ row: `early-${line.look.key}`, see: `named-see-${line.look.key}`, fine: `named-fine-${line.look.key}` }} />
      ))}
      {board.questions.map((question, at) => (
        <AskedRow key={question.key} beside={beside} said={questionText(question, board, words)} first={at === 0 && early.lines.length === 0} onSee={() => onSee(question)} onFine={() => fine(question)} ids={{ row: `question-${question.key}`, see: `see-${question.key}`, fine: `fine-${question.key}` }} />
      ))}
      {nothing && !few ? (
        <Text testID="nothing-more" style={{ paddingHorizontal: 16, paddingVertical: 12, fontSize: 16, color: p.ink2 }}>{es.board.nothingMore}</Text>
      ) : null}
      {board.setAside ? (
        <View style={{ flexDirection: 'row', alignItems: 'center', gap: 12, paddingHorizontal: 16, borderTopWidth: 1, borderTopColor: p.line }}>
          <Text style={{ flex: 1, fontSize: 14, color: p.ink3 }}>{asideLabel(board.setAside)}</Text>
          <TextAction label={es.board.showAgain} onPress={showAll} testID="show-again" />
        </View>
      ) : null}
      {failed ? <Text accessibilityRole="alert" style={{ paddingHorizontal: 16, paddingBottom: 10, fontSize: 14, color: p.ink }}>{es.board.failed}</Text> : null}
    </Card>
  );
}

/** The types of root the grid can be filtered by: those that have a row. */
function typesOf(board: MetricsBoard, types: readonly MetricType[]): MetricType[] {
  return types.filter((kind) => !kind.relation && board.rows.some((row) => row.typeId === kind.id));
}

function Filters({ board, types, filter, onFilter }: { board: MetricsBoard; types: readonly MetricType[]; filter: string; onFilter: (id: string) => void }) {
  const kinds = typesOf(board, types);
  if (kinds.length < 2) return null;
  return (
    <ScrollView horizontal showsHorizontalScrollIndicator={false} accessibilityLabel={es.board.filters} contentContainerStyle={{ gap: 6, paddingVertical: 6 }} style={{ flexGrow: 0 }}>
      <Chip label={es.board.all} on={filter === ''} onPress={() => onFilter('')} testID="filter-all" />
      {kinds.map((kind) => (
        <Chip key={kind.id} label={kind.plural} on={filter === kind.id} onPress={() => onFilter(kind.id)} testID={`filter-${kind.id}`} />
      ))}
    </ScrollView>
  );
}

/** The iPhone's rows: a name and its strip. */
function Strips({ ports, rows }: { ports: StoryPorts; rows: readonly BoardRow[] }) {
  const p = usePalette();
  return (
    <View testID="strips" style={{ borderRadius: 12, backgroundColor: p.raised, paddingVertical: 4 }}>
      {rows.map((row) => (
        <Pressable
          key={row.id}
          testID={`root-${row.id}`}
          accessibilityRole="button"
          accessibilityLabel={`${row.name}, ${fill(es.board.ofParts, { count: String(row.counts.filter(Boolean).length), total: String(ports.board.columns.length), plural: ports.words.plural })}`}
          onPress={() => ports.pick({ kind: 'route', root: row.id })}
          style={{ minHeight: 46, flexDirection: 'row', alignItems: 'center', gap: 8, paddingHorizontal: 16 }}
        >
          <Text numberOfLines={2} style={{ width: 104, fontSize: 16, color: p.ink }}>{row.name}</Text>
          <Strip board={ports.board} row={row} />
        </Pressable>
      ))}
    </View>
  );
}

const CELL = 36;
const WIDEST = 56;
const NAME = 158;
/** The iPhone's grid of a guide (iPhoneLibreMetricas): a shorter column of names and narrower ones of numbers. */
const PHONE_NAME = 96;
const PHONE_CELL = 30;

/** How large the grid is drawn: the iPad's, and the iPhone's (iPhoneLibreMetricas), whose rows take a finger beyond their lines. */
type Measures = { head: number; row: number; slop: number; square: number; ring: number; dash: { width: number; height: number } };
const ON_IPAD: Measures = { head: 44, row: 44, slop: 0, square: 26, ring: 2, dash: { width: 10, height: 4 } };
const ON_IPHONE: Measures = { head: 30, row: 38, slop: 3, square: 20, ring: 1.5, dash: { width: 8, height: 2 } };

function GridSquare({ ports, row, at, chosen, width, size }: { ports: StoryPorts; row: BoardRow; at: number; chosen: boolean; width: number; size: Measures }) {
  const p = usePalette();
  const column = ports.board.columns[at];
  if (!column) return null;
  const count = row.counts[at] ?? 0;
  const level = cellLevel(count);
  const outlined = !column.firm && level > 0;
  const open = () => ports.pick({ kind: 'cell', root: row.id, part: column.part.id });
  return (
    <Pressable
      testID={`cell-${row.id}-${column.part.id}`}
      accessibilityRole="button"
      accessibilityLabel={`${column.part.name}: ${timesLine(row.name, count)}`}
      accessibilityState={{ selected: chosen }}
      onPress={open}
      onLongPress={open}
      hitSlop={{ top: size.slop, bottom: size.slop }}
      style={{ width, height: size.row, alignItems: 'center', justifyContent: 'center' }}
    >
      <View style={{ padding: 2, borderRadius: 7, borderWidth: 2, borderColor: chosen ? p.moss : 'transparent' }}>
        <View
          style={
            level === 0
              ? { ...size.dash, borderRadius: 2, marginHorizontal: (size.square - size.dash.width) / 2, marginVertical: (18 - size.dash.height) / 2, backgroundColor: size === ON_IPAD ? p.sunk : p.line2 }
              : { width: size.square, height: 18, borderRadius: 5, backgroundColor: outlined ? 'transparent' : cellColour(p, level), borderWidth: outlined ? size.ring : 0, borderColor: level === 3 || size === ON_IPHONE ? p.moss : p.moss3 }
          }
        />
      </View>
    </Pressable>
  );
}

/** `plain` is the grid of a tree that tells no story (iPadLibreMetricas): the names and the numbers, nothing else. */
function Grid({ ports, rows, picked, plain }: { ports: StoryPorts; rows: readonly BoardRow[]; picked: Picked | null; plain: boolean }) {
  const p = usePalette();
  const { board, words } = ports;
  const pickedRoot = picked?.kind === 'route' || picked?.kind === 'decide' ? picked.root : null;
  const pickedCell = (row: BoardRow, part: string) => (picked?.kind === 'cell' || picked?.kind === 'phrases') && picked.root === row.id && picked.part === part;
  const groupHead = !plain && board.groups.length > 0 ? 20 : 0;
  const wide = useWide();
  const { fontScale } = useWindowDimensions();
  // The columns share the width there is, never narrower than a finger needs, and past that the grid scrolls.
  const [width, setWidth] = useState(0);
  // A guide's card is filled to its right edge (iPadLibreMetricas).
  // The iPhone's names grow with her text, up to half the card, so that they are not cut.
  const named = wide ? NAME : Math.min(Math.round(PHONE_NAME * fontScale), Math.max(PHONE_NAME, Math.floor(width / 2)));
  const least = wide ? CELL : PHONE_CELL;
  const size = wide ? ON_IPAD : ON_IPHONE;
  const cell = Math.min(plain ? Infinity : WIDEST, Math.max(least, Math.floor((width - named) / Math.max(1, board.columns.length))));
  return (
    <View testID="grid" accessibilityLabel={fill(es.board.grid, { noun: words.noun })} onLayout={(event) => setWidth(event.nativeEvent.layout.width)} style={{ flexDirection: 'row', marginTop: 8 }}>
      <View style={{ width: named }}>
        <View style={{ height: groupHead + size.head }} />
        {rows.map((row) => (
          <Pressable
            key={row.id}
            testID={`root-${row.id}`}
            accessibilityRole="button"
            accessibilityLabel={row.name}
            accessibilityState={{ selected: pickedRoot === row.id }}
            onPress={() => ports.pick({ kind: 'route', root: row.id })}
            hitSlop={{ top: size.slop, bottom: size.slop }}
            style={{ height: size.row, flexDirection: 'row', alignItems: 'center', gap: 8, borderTopWidth: 1, borderTopColor: p.line }}
          >
            {plain ? null : <Icon name={iconOf(row.icon)} size={14} color={p.ink3} />}
            <Text numberOfLines={wide ? 1 : 2} maxFontSizeMultiplier={1.4} style={{ flex: 1, fontSize: wide ? 13 : 15, lineHeight: wide ? 17 : 19, color: pickedRoot === row.id ? p.mossInk : p.ink, fontWeight: pickedRoot === row.id ? '600' : '400' }}>{row.name}</Text>
          </Pressable>
        ))}
      </View>
      <ScrollView horizontal showsHorizontalScrollIndicator={false}>
        <View>
          {groupHead ? (
            <View style={{ flexDirection: 'row', height: groupHead }}>
              {board.groups.map((group, at) => (
                <Text key={at} numberOfLines={1} style={{ width: group.columns * cell, paddingHorizontal: 4, fontSize: 11, color: p.ink3, borderLeftWidth: 1, borderLeftColor: p.line }}>
                  {group.label}
                </Text>
              ))}
            </View>
          ) : null}
          <View style={{ flexDirection: 'row', height: size.head }}>
            {board.columns.map((column, at) => {
              const on = picked?.kind === 'column' && picked.part === column.part.id;
              const open = () => ports.pick({ kind: 'column', part: column.part.id });
              return (
                <Pressable
                  key={column.part.id}
                  testID={`column-${column.part.id}`}
                  accessibilityRole="button"
                  accessibilityLabel={[column.part.name, presentLine(board, at)].filter(Boolean).join(', ')}
                  accessibilityState={{ selected: on }}
                  onPress={open}
                  onLongPress={open}
                  hitSlop={{ top: 44 - size.head }}
                  style={{ width: cell, height: size.head, alignItems: 'center', justifyContent: 'center' }}
                >
                  <View style={{ minWidth: cell, paddingVertical: 4, borderRadius: 5, backgroundColor: on ? p.mossTint : 'transparent', alignItems: 'center' }}>
                    <Text numberOfLines={1} maxFontSizeMultiplier={1.4} style={{ fontSize: 11, color: on ? p.mossInk : p.ink3 }}>{column.part.short}</Text>
                  </View>
                </Pressable>
              );
            })}
          </View>
          {rows.map((row) => (
            <View key={row.id} style={{ flexDirection: 'row', height: size.row, borderTopWidth: 1, borderTopColor: p.line }}>
              {board.columns.map((column, at) => (
                <GridSquare key={column.part.id} size={size} width={cell} ports={ports} row={row} at={at} chosen={pickedCell(row, column.part.id)} />
              ))}
            </View>
          ))}
        </View>
      </ScrollView>
    </View>
  );
}

function Legend() {
  const p = usePalette();
  const square = (colour: string, key: string) => <View key={key} style={{ width: 14, height: 10, borderRadius: 3, backgroundColor: colour }} />;
  return (
    <View style={{ flexDirection: 'row', alignItems: 'center', gap: 5 }}>
      <Text style={{ fontSize: 12, color: p.ink3 }}>{es.board.little}</Text>
      {[p.moss4, p.moss3, p.moss].map((colour) => square(colour, colour))}
      <Text style={{ fontSize: 12, color: p.ink3 }}>{es.board.lot}</Text>
      <View style={{ width: 14, height: 10, borderRadius: 3, borderWidth: 1.5, borderColor: p.moss3, marginLeft: 8 }} />
      <Text style={{ fontSize: 12, color: p.ink3 }}>{es.board.inDraft}</Text>
    </View>
  );
}

/** «Cómo se lee», the iPad's column while nothing is picked and there is room for it beside the grid. */
export function HowTo({ ports }: { ports: StoryPorts }) {
  const p = usePalette();
  if (usePanelPlacement() !== 'beside') return null;
  const one = oneOf(ports.words);
  const hint = (head: string, said: string) => (
    <View key={head}>
      <Text style={{ fontSize: 14, fontWeight: '600', color: p.ink }}>{head}</Text>
      <Text style={{ fontSize: 13, lineHeight: 19, color: p.ink3 }}>{said}</Text>
    </View>
  );
  return (
    <SidePanel testID="how-to" header={<Text style={{ paddingLeft: 4, fontSize: 17, fontWeight: '600', color: p.ink }}>{es.board.howTo}</Text>}>
      <View style={{ gap: 14 }}>
        <Text style={{ fontSize: 14, lineHeight: 21, color: p.ink2 }}>{fill(es.board.gridSays, { one })}</Text>
        {hint(es.board.touch.hold, fill(es.board.pointSays, { that: `${ports.words.gender === 'feminine' ? 'esa' : 'ese'} ${ports.words.noun}` }))}
        {hint(es.board.touch.cell, es.board.pressCellSays)}
        {hint(es.board.touch.name, es.board.pressNameSays)}
        {hint(es.board.why, es.board.whySays)}
      </View>
    </SidePanel>
  );
}

/** The page's name beside the tabs, on the iPad of a tree that tells a story; otherwise the tabs across. */
function Head({ story, tabs }: { story: boolean; tabs: ReactNode }) {
  const p = usePalette();
  const wide = useWide();
  if (!wide || !story) return tabs;
  return (
    <View style={{ flexDirection: 'row', alignItems: 'flex-start', gap: 16, paddingTop: 8, marginBottom: 6 }}>
      <View style={{ flex: 1 }}>
        <Text accessibilityRole="header" style={[prose(true, 28), { fontSize: 28, lineHeight: 36, color: p.ink }]}>{es.board.storyTitle}</Text>
        <Text style={{ fontSize: 14, lineHeight: 22, color: p.ink2 }}>{es.board.storyIntro}</Text>
      </View>
      {tabs}
    </View>
  );
}

/** Who or what comes out in each part: the grid, but for a story on the iPhone, which draws strips (iPhoneMetricas). */
function When({ ports, types, picked, story, filter, onFilter }: { ports: StoryPorts; types: readonly MetricType[]; picked: Picked | null; story: boolean; filter: string; onFilter: (id: string) => void }) {
  const p = usePalette();
  const wide = useWide();
  const { board, words } = ports;
  const rows = board.rows.filter((row) => !filter || row.typeId === filter);
  if (!story) {
    return (
      <>
        <Sec>{es.board.storyTitle}</Sec>
        <Filters board={board} types={types} filter={filter} onFilter={onFilter} />
        <View testID="grid-card" style={{ borderRadius: 12, backgroundColor: p.raised, paddingHorizontal: wide ? 14 : 12 }}>
          <Grid ports={ports} rows={rows} picked={picked} plain />
        </View>
        <Text style={{ marginTop: 6, marginHorizontal: 16, fontSize: 13, lineHeight: 18, color: p.ink3 }}>{phoneMetrics.pressToRead}</Text>
      </>
    );
  }
  return (
    <>
      {wide ? null : (
        <>
          <Sec>{es.board.storyTitle}</Sec>
          <Text style={{ marginHorizontal: 4, marginBottom: 4, fontSize: 14, lineHeight: 20, color: p.ink2 }}>{cellsNote(words)}</Text>
        </>
      )}
      <View style={wide ? { flexDirection: 'row', alignItems: 'center', gap: 12, marginTop: 14, flexWrap: 'wrap' } : undefined}>
        <Filters board={board} types={types} filter={filter} onFilter={onFilter} />
        {wide ? <View style={{ marginLeft: 'auto' }}><Legend /></View> : null}
      </View>
      {wide ? <Grid ports={ports} rows={rows} picked={picked} plain={false} /> : <Strips ports={ports} rows={rows} />}
    </>
  );
}

interface StoryProps {
  readonly work: string;
  /** Whether the tree tells a story, as its species says. */
  readonly story: boolean;
  readonly ports: StoryPorts;
  readonly types: readonly MetricType[];
  readonly picked: Picked | null;
  readonly tabs: ReactNode;
}

export function Story({ work, story, ports, types, picked, tabs }: StoryProps) {
  const p = usePalette();
  const [filter, setFilter] = useState('');
  const { board, words } = ports;
  const few = fewNote(board.columns.length, words);
  const see = (question: Question) => {
    const root = question.roots[0];
    if (!root) return;
    setFilter('');
    ports.pick({ kind: 'route', root: root.id });
  };
  return (
    <>
      <Head story={story} tabs={tabs} />
      {board.sharedNames.map((shared) => <SharedCard key={shared.key} shared={shared} ports={ports} />)}
      <Asked work={work} story={story} ports={ports} onSee={see} />
      <When ports={ports} types={types} picked={picked} story={story} filter={filter} onFilter={setFilter} />
      {few ? <Text testID="few" style={{ marginTop: 12, marginHorizontal: 4, fontSize: 14, lineHeight: 20, color: p.ink3 }}>{few}</Text> : null}
    </>
  );
}
