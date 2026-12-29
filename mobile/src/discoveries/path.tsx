// «Recorrido»: each secret along the work's first level, with who finds it out in each. On the iPhone a card for each one with its
// line down (E175); on the iPad the line lies under the name, and the detail stands at the right.
import { useState } from 'react';
import { Pressable, ScrollView, Text, View, useWindowDimensions } from 'react-native';
import type { Discoveries } from '@engine/bindings';
import { discoveries as copy } from '@ui/copy/discoveries';
import { es, fill } from '@ui/copy/es';
import { READER, happens, list, nameOf, partLabel, type Whose } from '@ui/rules/discoveries';
import { bands, type Line, type Mark } from '@ui/rules/discoveries-path';

import { usePalette, type Palette } from '../theme/palette';
import { Icon } from '../ui/Icon';
import { Group, Row, prose } from '../ui/kit';
import { discovered } from '../model/copy';
import { Ini } from './bits';
import { GuideDown, TraceDot } from './guide';

export interface PathProps {
  readonly read: Discoveries;
  readonly whose: Whose;
  readonly chosen: string | null;
  readonly wide: boolean;
  readonly onHistory: (secret: string) => void;
  readonly onMoment: (secret: string, who: string) => void;
}

/** The column «Estás en…» stands on; none when she writes nowhere. */
function hereColumn(read: Discoveries): number {
  return read.here === null ? -1 : (read.parts[read.here]?.group ?? -1);
}

/** «6 · La marea baja», or «Sin decidir» past the last one. */
function columnName(read: Discoveries, column: number): string {
  const group = read.groups[column];
  if (!group) return copy.undecidedColumn;
  return group.title ? `${group.label} · ${group.title}` : group.name;
}

/** The stretch from one column to the next: told, still to tell, or nothing. */
function stretch(line: Line, from: number, to: number): 'told' | 'coming' | null {
  const holds = (span: readonly [number, number] | null) => span !== null && from >= span[0] && to <= span[1];
  if (holds(line.told)) return 'told';
  return holds(line.coming) ? 'coming' : null;
}

const strokeOf = (kind: 'told' | 'coming' | null, p: Palette) => (kind === 'told' ? p.moss : kind === 'coming' ? p.line2 : 'transparent');

/** Who stands at one column of a line: circles, or in a guide a dot. */
function Who({ mark, early }: { mark: Mark; early?: boolean }) {
  const p = usePalette();
  if (mark.dot) {
    const kind = mark.dot === 'ask' || mark.dot === 'planned' ? 'unset' : mark.dot === 'named' && early ? 'early' : mark.dot;
    return (
      <View testID={`dot-${mark.dot}`}>
        <TraceDot kind={kind} />
      </View>
    );
  }
  return (
    <View style={{ flexDirection: 'row' }}>
      {mark.circles.map((circle, at) => (
        <View key={circle.id} style={{ marginLeft: at ? -5 : 0 }}>
          <Ini circle={circle} size={26} />
        </View>
      ))}
      {mark.more ? <Text style={{ alignSelf: 'center', marginLeft: 4, fontSize: 12, color: p.ink3 }}>{mark.more}</Text> : null}
    </View>
  );
}

function press(line: Line, mark: Mark, props: PathProps): void {
  if (mark.pending) props.onMoment(line.secret, mark.who);
  else props.onHistory(line.secret);
}

/** What one step says: who knows or suspects it already, or who is going to find it out; a guide's line says it itself. */
function stepWords(line: Line, mark: Mark, read: Discoveries): string {
  if (mark.dot) return mark.label;
  const secret = read.secrets.findIndex((one) => one.id === line.secret);
  const moments = read.moments.filter((one) => one.secret === secret && (one.at === null ? read.groups.length : (read.parts[one.at]?.group ?? 0)) === mark.column);
  const who = [...new Set(moments.flatMap((moment) => moment.who))];
  if (mark.pending) return happens(read, 'knows', who).replace(/\.$/, '');
  const names = list(who.map((one) => nameOf(read, one)));
  return moments.every((moment) => moment.know === 'suspects') ? fill(who.length > 1 ? copy.suspectMany : copy.suspectOne, { names }) : names;
}

function Step({ line, mark, next, props }: { line: Line; mark: Mark; next: Mark | undefined; props: PathProps }) {
  const p = usePalette();
  const here = hereColumn(props.read);
  const undecided = mark.column === props.read.groups.length;
  const where = undecided ? copy.pickCircle : partLabel(props.read, mark.at);
  const words = stepWords(line, mark, props.read);
  const last = here >= 0 && mark.column <= here && (!next || next.column > here);
  return (
    <Pressable
      testID={`mark-${line.secret}-${mark.column}`}
      accessibilityRole="button"
      accessibilityLabel={`${line.name}: ${words}, ${undecided ? copy.undecidedColumn : where}`}
      onPress={() => press(line, mark, props)}
      style={{ flexDirection: 'row', gap: 12, minHeight: 46 }}
    >
      <View style={{ width: 62, alignItems: 'center' }}>
        <Who mark={mark} />
        <View style={{ flex: 1, width: 2, minHeight: 8, backgroundColor: strokeOf(next ? stretch(line, mark.column, next.column) : null, p) }} />
      </View>
      <View style={{ flex: 1, paddingBottom: 10 }}>
        <View style={{ flexDirection: 'row', alignItems: 'flex-start', gap: 8, minHeight: 26 }}>
          <Text style={{ flex: 1, fontSize: 15, lineHeight: 20, color: p.ink }}>{words}</Text>
          <Text style={{ fontSize: 14, lineHeight: 20, fontWeight: undecided ? '600' : '400', color: undecided ? p.moss : p.ink3 }}>{where}</Text>
        </View>
        {last ? <Text style={{ marginTop: 6, fontSize: 13, fontWeight: '600', color: p.mossInk }}>{es.outlineViews.here}</Text> : null}
      </View>
    </Pressable>
  );
}

/** The line down a card of the iPhone: one step for each column where something happens. */
function Down({ line, props }: { line: Line; props: PathProps }) {
  return (
    <View>
      {line.marks.map((mark, at) => <Step key={mark.column} line={line} mark={mark} next={line.marks[at + 1]} props={props} />)}
    </View>
  );
}

const COLUMN = 72;
const LAST = 76;
/** The small words of the columns grow with her text size only this far, and the columns with them. */
const GROWTH = 1.5;

function Cell({ line, props, column, width, early }: { line: Line; props: PathProps; column: number; width: number; early: boolean }) {
  const p = usePalette();
  const here = hereColumn(props.read);
  const count = props.read.groups.length;
  const mark = line.marks.find((one) => one.column === column);
  return (
    <View style={{ width, alignItems: 'center', backgroundColor: column === here ? p.mossWash : 'transparent' }}>
      <Text numberOfLines={1} maxFontSizeMultiplier={GROWTH} style={{ fontSize: 11, color: column === here ? p.mossInk : p.ink3 }}>
        {column === count ? copy.undecidedColumn : column === here ? fill(copy.here, { group: props.read.groups[column]!.label }) : props.read.groups[column]!.label}
      </Text>
      <View style={{ alignSelf: 'stretch', height: 34, justifyContent: 'center', alignItems: 'center' }}>
        <View style={{ position: 'absolute', left: 0, right: '50%', height: 2, backgroundColor: strokeOf(column ? stretch(line, column - 1, column) : null, p) }} />
        <View style={{ position: 'absolute', left: '50%', right: 0, height: 2, backgroundColor: strokeOf(stretch(line, column, column + 1), p) }} />
        {mark ? <Who mark={mark} early={early} /> : null}
      </View>
      {mark ? (
        <Pressable testID={`mark-${line.secret}-${column}`} accessibilityRole="button" accessibilityLabel={`${line.name}: ${mark.label}`} onPress={() => press(line, mark, props)} style={{ position: 'absolute', top: 0, bottom: 0, left: 0, right: 0 }} />
      ) : null}
      <Text maxFontSizeMultiplier={GROWTH} style={{ minHeight: 18, fontSize: 12, textAlign: 'center', color: p.ink2 }}>{mark?.label ?? ''}</Text>
    </View>
  );
}

/** The line across, under the name, on the iPad: every column of the work, and «Sin decidir» last, which never scrolls away. */
function Across({ line, props, early }: { line: Line; props: PathProps; early: boolean }) {
  const scale = Math.min(GROWTH, Math.max(1, useWindowDimensions().fontScale));
  const here = hereColumn(props.read);
  const count = props.read.groups.length;
  const width = COLUMN * scale;
  return (
    <View style={{ flexDirection: 'row' }}>
      <ScrollView horizontal showsHorizontalScrollIndicator={false} style={{ flex: 1 }} contentContainerStyle={{ flexGrow: 1 }} contentOffset={{ x: Math.max(0, (here - 2) * width), y: 0 }}>
        {Array.from({ length: count }, (_, column) => (
          <Cell key={column} line={line} props={props} column={column} width={width} early={early} />
        ))}
      </ScrollView>
      <Cell line={line} props={props} column={count} width={LAST * scale} early={early} />
    </View>
  );
}

/** `early` is a guide's line whose name is met before it is explained, or is never explained. */
function Card({ line, props, early = false }: { line: Line; props: PathProps; early?: boolean }) {
  const p = usePalette();
  return (
    <View testID={`line-${line.secret}`} style={{ marginBottom: 10, padding: 14, borderRadius: 12, backgroundColor: p.raised, boxShadow: `0 0 0 ${props.chosen === line.secret ? 1.5 : 1}px ${props.chosen === line.secret ? p.moss : p.line}` }}>
      <Pressable testID={`line-head-${line.secret}`} accessibilityRole="button" accessibilityLabel={[line.name, line.said, line.unnamed].filter(Boolean).join(', ')} onPress={() => props.onHistory(line.secret)} style={{ minHeight: 44, marginBottom: 6 }}>
        <Text style={[prose(), { fontSize: 18, lineHeight: 24, color: p.ink }]}>{line.name}</Text>
        {line.said ? <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{line.said}</Text> : null}
        {line.unnamed ? <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{line.unnamed}</Text> : null}
      </Pressable>
      {props.wide ? <Across line={line} props={props} early={early} /> : props.read.readerOnly ? (
        <GuideDown read={props.read} line={line} early={early} onHistory={() => props.onHistory(line.secret)} onPlace={() => props.onMoment(line.secret, READER)} />
      ) : <Down line={line} props={props} />}
    </View>
  );
}

export function Path(props: PathProps) {
  const p = usePalette();
  const [closedOpen, setClosedOpen] = useState(false);
  const view = bands(props.read, props.whose);
  return (
    <View testID="path">
      {view.open.map((band) => (
        <View key={band.id} testID={`band-${band.id}`}>
          <Text accessibilityRole="header" style={{ marginTop: 12, fontSize: 15, fontWeight: '600', color: p.ink }}>{band.title}</Text>
          {band.detail ? <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{band.detail}</Text> : null}
          <View style={{ height: 8 }} />
          {band.lines.map((line) => <Card key={line.secret} line={line} props={props} early={band.id === 'early' || band.id === 'missing'} />)}
        </View>
      ))}
      {view.closed.length ? (
        <View>
          <Group style={{ marginTop: 12, marginBottom: closedOpen ? 12 : 0 }}>
            <Row title={props.read.readerOnly ? discovered.inOrder : discovered.closed} meta={String(view.closed.length)} chevron={closedOpen ? 'down' : 'right'} onPress={() => setClosedOpen(!closedOpen)} testID="closed" />
          </Group>
          {closedOpen ? view.closed.map((line) => <Card key={line.secret} line={line} props={props} />) : null}
        </View>
      ) : null}
    </View>
  );
}
