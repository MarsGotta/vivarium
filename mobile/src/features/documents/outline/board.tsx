// The Tablero (`iPhoneEscaletaTablero`, `iPadEscaletaTablero`): a column for each station and a card for each part. A press edits the card
// where it is; holding a card that is not published carries it to another place, and the editing card has the same moves as buttons.
import { useEffect, useMemo, useRef, useState, type ComponentRef } from 'react';
import { PanResponder, Pressable, ScrollView, Text, View } from 'react-native';
import type { BranchMove, OutlineStation, OutlineUnit, OutlineView } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';
import { cardTitle, lineText } from '@ui/rules/documents/outline-edit';
import { columnMeta, shapeOf, stopDay } from '@ui/rules/documents/outline-views';

import { toneIndex } from '../docs';
import { outlineCopy } from '../../../copy/outline-copy';
import { addStationLabel, dropAt, endOf, openUnitLabel, shownUnits, stationName, type Place } from './outline';
import { usePalette, withAlpha } from '../../../theme/palette';
import { Icon } from '../../../ui/Icon';
import { Btn, prose } from '../../../ui/kit';
import { StateDot } from '../chrome';
import { FoundLines, useFoundIn } from './found';
import { NarratorChoice, StopDot, SummaryEditor } from './parts';

const copy = es.outlineViews;

export interface BoardProps {
  readonly view: OutlineView;
  readonly wide: boolean;
  readonly hide: boolean;
  readonly editing: string | null;
  readonly changed: ReadonlySet<string>;
  readonly told: boolean;
  readonly onEdit: (id: string | null) => void;
  readonly onSummary: (unit: string, text: string) => void;
  readonly onNarrator: (unit: string, name: string) => void;
  readonly onMove: (unit: string, action: BranchMove, station?: string) => void;
  readonly onAdd: (parent: string) => void;
  readonly onAddStation: () => void;
  readonly onStation: (station: OutlineStation) => void;
  readonly onOpen: (unit: OutlineUnit) => void;
}

interface Carry {
  readonly unit: OutlineUnit;
  readonly x: number;
  readonly y: number;
  readonly cards: readonly Place[];
  readonly columns: readonly Place[];
  readonly origin: { readonly x: number; readonly y: number };
}

type Node = ComponentRef<typeof View>;
type Nodes = Map<string, Node>;

function measure(nodes: Nodes): Place[] {
  const places: Place[] = [];
  for (const [id, node] of nodes) node.measureInWindow((x, y, width, height) => places.push({ id, x, y, width, height }));
  return places;
}

/** Keeps the nodes of the cards and columns, so that they can be measured when one is picked up. */
function keep(nodes: Nodes, id: string) {
  return (node: Node | null) => {
    if (node) nodes.set(id, node);
    else nodes.delete(id);
  };
}

/** The card carried by the finger: where it is, and what letting go there would do. */
function useCarry(onMove: BoardProps['onMove']) {
  const [carry, setCarry] = useState<Carry | null>(null);
  const live = useRef<Carry | null>(null);
  const held = useRef(false);
  const root = useRef<Node>(null);
  const cards = useRef<Nodes>(new Map()).current;
  const columns = useRef<Nodes>(new Map()).current;
  const set = (next: Carry | null) => {
    live.current = next;
    setCarry(next);
  };
  const pick = (unit: OutlineUnit, x: number, y: number) => {
    held.current = false;
    let origin = { x: 0, y: 0 };
    root.current?.measureInWindow((left, top) => {
      origin = { x: left, y: top };
    });
    set({ unit, x, y, origin, cards: measure(cards), columns: measure(columns) });
  };
  const move = useRef(onMove);
  move.current = onMove;
  const responder = useMemo(
    () =>
      PanResponder.create({
        onMoveShouldSetPanResponderCapture: () => live.current !== null,
        onPanResponderGrant: () => {
          held.current = true;
        },
        onPanResponderTerminationRequest: () => false,
        onPanResponderMove: (event) => {
          const at = live.current;
          if (at) set({ ...at, x: event.nativeEvent.pageX, y: event.nativeEvent.pageY });
        },
        onPanResponderRelease: () => {
          const at = live.current;
          set(null);
          const action = at ? dropAt(at.x, at.y, at.unit.id, at.cards, at.columns) : null;
          if (at && action) move.current(at.unit.id, action);
        },
        onPanResponderTerminate: () => set(null),
      }),
    [],
  );
  /** A finger lifted where it picked the card up: nothing moved. */
  const drop = () => {
    if (!held.current) set(null);
  };
  return { carry, pick, drop, root, cards, columns, handlers: responder.panHandlers };
}

type Carried = ReturnType<typeof useCarry>;

function EditingCard({ view, unit, station, props }: { view: OutlineView; unit: OutlineUnit; station: number; props: BoardProps }) {
  const p = usePalette();
  const elsewhere = view.stations.filter((_, at) => at !== station);
  return (
    <View testID={`editing-${unit.id}`} style={{ padding: 12, borderRadius: 10, backgroundColor: p.raised, gap: 10, boxShadow: `0 0 0 1.5px ${p.moss}` }}>
      <Text style={{ fontSize: 14, fontWeight: '600', color: p.ink }}>{cardTitle(unit)}</Text>
      <SummaryEditor unit={unit} onSave={(text) => props.onSummary(unit.id, text)} onDone={() => props.onEdit(null)} />
      {props.told ? (
        <View style={{ borderTopWidth: 1, borderTopColor: p.line, paddingTop: 10, alignItems: 'flex-start' }}>
          <NarratorChoice view={view} unit={unit} onPick={(name) => props.onNarrator(unit.id, name)} />
        </View>
      ) : null}
      {unit.movable && unit.state !== 'published' ? (
        <View style={{ borderTopWidth: 1, borderTopColor: p.line, paddingTop: 10, flexDirection: 'row', flexWrap: 'wrap', gap: 6 }}>
          <Btn small variant="secondary" label={copy.moveBefore} onPress={() => props.onMove(unit.id, { kind: 'up' })} testID="card-up" />
          <Btn small variant="secondary" label={copy.moveAfter} onPress={() => props.onMove(unit.id, { kind: 'down' })} testID="card-down" />
          {elsewhere.map((other) => (
            <Btn
              key={other.id}
              small
              variant="quiet"
              label={fill(outlineCopy.moveTo, { station: stationName(other, view.stations.indexOf(other)) })}
              onPress={() => props.onMove(unit.id, { kind: 'into', target: endOf(other) }, other.heading)}
              testID={`card-to-${view.stations.indexOf(other)}`}
            />
          ))}
        </View>
      ) : null}
      <Btn small variant="quiet" label={openUnitLabel(unit, view)} onPress={() => props.onOpen(unit)} testID="card-open" />
    </View>
  );
}

function Card({ view, unit, props, carried }: { view: OutlineView; unit: OutlineUnit; props: BoardProps; carried: Carried }) {
  const p = usePalette();
  const said = lineText(unit);
  const found = useFoundIn(unit.id);
  const dragged = carried.carry?.unit.id === unit.id;
  const movable = unit.movable && unit.state !== 'published';
  const over = carried.carry ? dropAt(carried.carry.x, carried.carry.y, carried.carry.unit.id, carried.carry.cards, carried.carry.columns) : null;
  const mark = over && over.kind !== 'into' && 'target' in over && over.target === unit.id ? over.kind : null;
  const line = (
    <View style={{ height: 36, marginVertical: 4, borderRadius: 8, borderWidth: 1.5, borderStyle: 'dashed', borderColor: p.mossLine, backgroundColor: p.mossWash }} />
  );
  return (
    <View ref={keep(carried.cards, unit.id)} collapsable={false}>
      {mark === 'before' ? line : null}
      <Pressable
        testID={`card-${unit.id}`}
        accessibilityRole="button"
        accessibilityLabel={[cardTitle(unit), said, ...found].filter(Boolean).join(', ')}
        accessibilityHint={movable ? copy.moveInBoard.replace('{units}', view.unitType.plural) : undefined}
        onPress={() => props.onEdit(unit.id)}
        onLongPress={movable ? (event) => carried.pick(unit, event.nativeEvent.pageX, event.nativeEvent.pageY) : undefined}
        onPressOut={carried.drop}
        style={{
          paddingHorizontal: 12,
          paddingVertical: 10,
          borderRadius: 10,
          backgroundColor: props.changed.has(unit.id) ? p.mossTint : p.raised,
          borderLeftWidth: 3,
          borderLeftColor: p.hilo[toneIndex(unit.tone)],
          opacity: dragged ? 0.35 : 1,
          boxShadow: unit.current ? `0 0 0 1.5px ${p.moss}` : `0 1px 2px ${withAlpha(p.shadowRgb, 0.08)}`,
        }}
      >
        <View style={{ flexDirection: 'row', alignItems: 'center', gap: 8 }}>
          <Text style={{ flex: 1, fontSize: props.wide ? 12 : 14, fontWeight: '600', color: p.ink }}>{cardTitle(unit)}</Text>
          <StateDot shape={shapeOf(unit.state)} />
        </View>
        <Text style={[prose(false), { marginTop: 4, fontSize: props.wide ? 13 : 14, lineHeight: props.wide ? 19 : 20, color: said ? p.ink2 : p.ink3 }]}>{said || copy.summaryPlaceholder}</Text>
        <FoundLines branch={unit.id} />
      </Pressable>
      {mark === 'after' ? line : null}
    </View>
  );
}

function ColumnHead({ view, station, at, onStation }: { view: OutlineView; station: OutlineStation; at: number; onStation: BoardProps['onStation'] }) {
  const p = usePalette();
  return (
    <Pressable accessibilityRole="button" accessibilityLabel={station.heading} onPress={() => onStation(station)} testID={`column-head-${at}`} style={{ minHeight: 44, flexDirection: 'row', alignItems: 'center', gap: 8, paddingHorizontal: 4 }}>
      <StopDot number={String(station.number ?? at + 1)} state={station.state} size={18} />
      <Text numberOfLines={1} style={{ flex: 1, fontSize: 14, fontWeight: '600', color: p.ink }}>
        {station.name || copy.untitled}
      </Text>
      <Text style={{ fontSize: 12, color: p.ink3 }}>{[stopDay(station.from), columnMeta(station, view)].filter(Boolean).join(' · ')}</Text>
    </Pressable>
  );
}

function Column({ station, at, width, props, carried }: { station: OutlineStation; at: number; width: number; props: BoardProps; carried: Carried }) {
  const p = usePalette();
  const { view } = props;
  return (
    <View ref={keep(carried.columns, endOf(station))} collapsable={false} testID={`column-${at}`} style={{ width, gap: 8 }}>
      <ColumnHead view={view} station={station} at={at} onStation={props.onStation} />
      {shownUnits(station, props.hide).map((unit) =>
        props.editing === unit.id ? (
          <EditingCard key={unit.id} view={view} unit={unit} station={at} props={props} />
        ) : (
          <Card key={unit.id} view={view} unit={unit} props={props} carried={carried} />
        ),
      )}
      <Pressable accessibilityRole="button" onPress={() => props.onAdd(endOf(station))} testID={`add-part-${at}`} style={{ minHeight: 44, flexDirection: 'row', alignItems: 'center', justifyContent: 'center', gap: 6 }}>
        <Icon name="plus" size={14} color={p.ink3} />
        <Text style={{ fontSize: 13, color: p.ink3 }}>{fill(copy.add, { noun: view.unitType.noun })}</Text>
      </Pressable>
    </View>
  );
}

function Ghost({ carry }: { carry: Carry }) {
  const p = usePalette();
  return (
    <View pointerEvents="none" style={{ position: 'absolute', left: carry.x - carry.origin.x - 110, top: carry.y - carry.origin.y - 30, width: 220, padding: 10, borderRadius: 10, backgroundColor: p.raised, transform: [{ rotate: '2deg' }], boxShadow: `0 10px 24px -6px ${withAlpha(p.shadowRgb, 0.35)}` }}>
      <Text style={{ fontSize: 13, fontWeight: '600', color: p.ink }}>{cardTitle(carry.unit)}</Text>
      <Text numberOfLines={2} style={[prose(false), { marginTop: 2, fontSize: 13, color: p.ink2 }]}>{lineText(carry.unit)}</Text>
    </View>
  );
}

/** Where the board stands: the phone opens on the column of «Estás aquí», and the card being edited is kept in sight, with the column
 * before it on the iPad. */
function useColumns({ view, wide, editing }: BoardProps) {
  const width = wide ? 252 : 300;
  const step = width + (wide ? 14 : 10);
  const at = editing === null ? -1 : view.stations.findIndex((station) => station.units.some((unit) => unit.id === editing));
  const focus = at >= 0 ? Math.max(0, wide ? at - 1 : at) : null;
  const first = focus ?? (wide ? 0 : (view.here ?? 0));
  const scroll = useRef<ComponentRef<typeof ScrollView>>(null);
  const [start] = useState(() => ({ x: first * step, y: 0 }));
  const [shown, setShown] = useState(first);
  useEffect(() => {
    if (focus !== null) scroll.current?.scrollTo({ x: focus * step });
  }, [focus, step]);
  const onScroll = (x: number) => setShown(Math.min(view.stations.length - 1, Math.max(0, Math.round(x / step))));
  return { width, scroll, start, shown, onScroll };
}

/** The dots under the columns of the iPhone: which one is in view. */
function Dots({ count, shown }: { count: number; shown: number }) {
  const p = usePalette();
  return (
    <View testID="column-dots" accessibilityElementsHidden style={{ flexDirection: 'row', justifyContent: 'center', gap: 6, paddingTop: 10 }}>
      {Array.from({ length: count }, (_, at) => (
        <View key={at} style={{ width: 7, height: 7, borderRadius: 4, backgroundColor: at === shown ? p.ink2 : p.line2 }} />
      ))}
    </View>
  );
}

export function Board(props: BoardProps) {
  const p = usePalette();
  const carried = useCarry(props.onMove);
  const { view, wide } = props;
  const { width, scroll, start, shown, onScroll } = useColumns(props);
  return (
    <View ref={carried.root} collapsable={false} testID="tablero" {...carried.handlers} style={{ marginHorizontal: wide ? 0 : -16 }}>
      <ScrollView ref={scroll} contentOffset={start} onScroll={wide ? undefined : (event) => onScroll(event.nativeEvent.contentOffset.x)} scrollEventThrottle={32} horizontal scrollEnabled={!carried.carry} snapToInterval={wide ? undefined : width + 10} decelerationRate="fast" keyboardShouldPersistTaps="handled" contentContainerStyle={{ paddingHorizontal: 16, gap: wide ? 14 : 10, alignItems: 'flex-start' }}>
        {view.stations.map((station, at) => (
          <Column key={station.id} station={station} at={at} width={width} props={props} carried={carried} />
        ))}
        <Pressable accessibilityRole="button" onPress={props.onAddStation} testID="add-station-column" style={{ width: 160, minHeight: 44, flexDirection: 'row', alignItems: 'center', justifyContent: 'center', gap: 6 }}>
          <Icon name="plus" size={14} color={p.ink3} />
          <Text style={{ fontSize: 13, color: p.ink3 }}>{addStationLabel(view)}</Text>
        </Pressable>
      </ScrollView>
      {wide ? null : <Dots count={view.stations.length} shown={shown} />}
      {carried.carry ? <Ghost carry={carried.carry} /> : null}
    </View>
  );
}
