// The Recorrido on the iPhone (`iPhoneEscaleta`): the stations down the screen; pressing one opens its parts below, and pressing a part
// opens its sheet. Nothing here leaves the Escaleta.
import { useState } from 'react';
import { Pressable, Text, View } from 'react-native';
import type { OutlineStation, OutlineUnit, OutlineView } from '@engine/bindings';
import { es } from '@ui/copy/es';
import { lineText } from '@ui/rules/documents/outline-edit';
import { shapeOf, stopDay, visibleLines } from '@ui/rules/documents/outline-views';

import { toneIndex } from '../docs';
import { addUnitLabel, endOf, stationHeading, toOpen } from './outline';
import { usePalette } from '../../../theme/palette';
import { Icon } from '../../../ui/Icon';
import { prose } from '../../../ui/kit';
import { Pov, StateDot } from '../chrome';
import { FoundLines, useFoundIn } from './found';
import { Cap, capText, Squares, StopDot } from './parts';

const copy = es.outlineViews;

export interface PhoneRouteProps {
  readonly view: OutlineView;
  readonly lines: readonly string[] | null;
  readonly changed: ReadonlySet<string>;
  readonly onUnit: (id: string) => void;
  readonly onAdd: (parent: string) => void;
  readonly onStation: (station: OutlineStation) => void;
}

function UnitLine({ unit, divider, marked, onPress }: { unit: OutlineUnit; divider: boolean; marked: boolean; onPress: () => void }) {
  const p = usePalette();
  const found = useFoundIn(unit.id);
  return (
    <Pressable accessibilityRole="button" accessibilityLabel={[unit.title, unit.narrator, lineText(unit), ...found].filter(Boolean).join(', ')} onPress={onPress} testID={`unit-${unit.id}`} style={{ minHeight: 44, paddingVertical: 8, paddingHorizontal: 14, flexDirection: 'row', alignItems: 'center', gap: 12, backgroundColor: marked || unit.current ? p.mossTint : 'transparent' }}>
      {divider ? <View style={{ position: 'absolute', top: 0, left: 14, right: 0, height: 1, backgroundColor: p.line }} /> : null}
      <View style={{ flex: 1 }}>
        <Text style={{ fontSize: 16, lineHeight: 21, color: p.ink }}>{unit.narrator && !unit.eve ? `${unit.title} · ${unit.narrator}` : unit.title}</Text>
        <FoundLines branch={unit.id} />
      </View>
      {unit.eve && unit.narrator ? <Pov name={unit.narrator} tone={toneIndex(unit.tone)} /> : null}
      <StateDot shape={shapeOf(unit.state)} />
    </Pressable>
  );
}

function Units({ view, station, changed, onUnit, onAdd }: Pick<PhoneRouteProps, 'view' | 'changed' | 'onUnit' | 'onAdd'> & { station: OutlineStation }) {
  const p = usePalette();
  const empty = station.units.length === 0;
  return (
    <View style={{ marginTop: 8, borderRadius: 12, backgroundColor: p.raised, overflow: 'hidden', boxShadow: `0 0 0 1px ${p.mossLine}, 0 0 0 4px ${p.mossTint}` }}>
      {empty ? <Text style={[prose(false), { padding: 14, paddingBottom: 4, fontSize: 15, color: p.ink2 }]}>{copy.firstUnitQuestion}</Text> : null}
      {station.units.map((unit, at) => (
        <UnitLine key={unit.id} unit={unit} divider={at > 0} marked={changed.has(unit.id)} onPress={() => onUnit(unit.id)} />
      ))}
      <Pressable accessibilityRole="button" onPress={() => onAdd(endOf(station))} testID={`add-unit-${station.id}`} style={{ minHeight: 44, paddingHorizontal: 14, flexDirection: 'row', alignItems: 'center', gap: 8 }}>
        {empty ? null : <View style={{ position: 'absolute', top: 0, left: 14, right: 0, height: 1, backgroundColor: p.line }} />}
        <Icon name="plus" size={16} color={p.moss} />
        <Text style={{ fontSize: 16, color: p.moss }}>{addUnitLabel(view)}</Text>
      </Pressable>
    </View>
  );
}

function Stop(props: PhoneRouteProps & { station: OutlineStation; at: number; open: boolean; onToggle: () => void }) {
  const p = usePalette();
  const { view, station, at, open, onToggle, lines, onStation } = props;
  const drawn = visibleLines(view.lines, lines);
  const marked = station.marks.filter((mark) => drawn.includes(mark.line));
  const last = at === view.stations.length - 1;
  return (
    <View testID={`stop-${at}`} style={{ flexDirection: 'row', gap: 10, paddingBottom: 14 }}>
      {last ? null : <View style={{ position: 'absolute', left: 13, top: 24, bottom: -2, width: 2, backgroundColor: station.state === 'published' ? p.moss : p.line2 }} />}
      <StopDot number={String(station.number ?? at + 1)} state={station.state} size={28} />
      <View style={{ flex: 1 }}>
        <Pressable accessibilityRole="button" accessibilityState={{ expanded: open }} accessibilityLabel={[stationHeading(station, view), ...marked.map((mark) => view.lines[mark.line]?.name)].filter(Boolean).join(', ')} onPress={onToggle} onLongPress={() => onStation(station)} testID={`stop-toggle-${at}`} style={{ minHeight: 44 }}>
          <View style={{ flexDirection: 'row', alignItems: 'baseline', flexWrap: 'wrap', gap: 8, marginTop: 3 }}>
            <Text style={{ flexShrink: 1, fontSize: 16, lineHeight: 21, fontWeight: '600', color: p.ink }}>{station.name || copy.untitled}</Text>
            <Text style={{ fontSize: 13, color: p.ink3 }}>{stopDay(station.from)}</Text>
            {view.here === at ? <Text style={{ marginLeft: 'auto', fontSize: 11, fontWeight: '600', letterSpacing: 0.44, textTransform: 'uppercase', color: p.moss }}>{copy.here}</Text> : null}
          </View>
          {station.summary ? <Text style={[prose(false), { marginTop: 3, fontSize: 15, lineHeight: 21, color: p.ink2 }]}>{station.summary}</Text> : null}
          <View style={{ flexDirection: 'row', alignItems: 'center', flexWrap: 'wrap', gap: 6, marginTop: 5 }}>
            {station.groups.map((group) => (
              <Cap key={group.id} text={capText(group.number, group.narrator)} tone={group.tone} />
            ))}
            <View style={{ flexDirection: 'row', gap: 3 }}>
              {marked.map((mark) => (
                <View key={mark.line} style={{ width: 4 + Math.min(mark.strength, 3) * 2, height: 4 + Math.min(mark.strength, 3) * 2, borderRadius: 5, backgroundColor: p.hilo[toneIndex(view.lines[mark.line]?.tone)] }} />
              ))}
            </View>
            <View style={{ marginLeft: 'auto' }}>
              <Squares states={station.units.map((unit) => unit.state)} />
            </View>
          </View>
        </Pressable>
        {open ? (
          <View testID={`units-${at}`}>
            <Units {...props} />
            <Pressable accessibilityRole="button" onPress={() => onStation(station)} testID={`edit-station-${at}`} style={{ minHeight: 44, justifyContent: 'center', paddingHorizontal: 4 }}>
              <Text style={{ fontSize: 14, color: p.ink3 }}>{copy.editStation.replace('{noun}', view.stationType.noun)}</Text>
            </Pressable>
          </View>
        ) : null}
      </View>
    </View>
  );
}

export function PhoneRoute(props: PhoneRouteProps) {
  const p = usePalette();
  const { view } = props;
  const [opened, setOpened] = useState<ReadonlySet<number>>(() => new Set(view.here === null ? [] : [view.here]));
  const toggle = (at: number) => {
    const next = new Set(opened);
    if (!next.delete(at)) next.add(at);
    setOpened(next);
  };
  return (
    <View testID="recorrido">
      <Text style={{ marginHorizontal: 4, marginBottom: 14, fontSize: 13, lineHeight: 18, color: p.ink3 }}>{toOpen(view)}</Text>
      <View style={{ marginLeft: 6 }}>
        {view.stations.map((station, at) => (
          <Stop key={station.id} {...props} station={station} at={at} open={opened.has(at)} onToggle={() => toggle(at)} />
        ))}
      </View>
    </View>
  );
}
