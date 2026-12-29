// The outline of a work that comes out together (LibreOrden): no dates and no road, only the order it is read in. A card for each
// station with what the reader takes from it, and under an open one its texts and where each stands.
import { useState } from 'react';
import { Pressable, Text, View } from 'react-native';
import type { OutlineStation, OutlineUnit, OutlineView } from '@engine/bindings';

import { approvedLine, knowsLine, stationCount, textState } from '../../model/reading-order';
import { usePalette } from '../../theme/palette';
import { prose } from '../../ui/kit';
import { StopDot } from './parts';

export interface ReadingOrderProps {
  readonly view: OutlineView;
  readonly onUnit: (id: string) => void;
  readonly onStation: (station: OutlineStation) => void;
}

function TextRow({ view, unit, onPress }: { view: OutlineView; unit: OutlineUnit; onPress: () => void }) {
  const p = usePalette();
  const word = textState(view, unit);
  return (
    <Pressable accessibilityRole="button" accessibilityLabel={`${unit.title}, ${word}`} onPress={onPress} testID={`unit-${unit.id}`} style={{ minHeight: 44, paddingVertical: 8, paddingHorizontal: 14, flexDirection: 'row', alignItems: 'center', flexWrap: 'wrap', columnGap: 12, borderTopWidth: 1, borderTopColor: p.line, backgroundColor: unit.current ? p.mossTint : 'transparent' }}>
      <Text style={{ flexGrow: 1, flexShrink: 1, fontSize: 16, lineHeight: 21, color: p.ink }}>{unit.title}</Text>
      <Text style={{ fontSize: 15, color: p.ink3 }}>{word}</Text>
    </Pressable>
  );
}

function Card({ view, station, at, open, onToggle, onUnit, onStation }: ReadingOrderProps & { station: OutlineStation; at: number; open: boolean; onToggle: () => void }) {
  const p = usePalette();
  const knows = knowsLine(station, at);
  return (
    <View testID={`stop-${at}`} style={{ marginBottom: 8, borderRadius: 12, backgroundColor: p.raised, overflow: 'hidden' }}>
      <Pressable accessibilityRole="button" accessibilityState={{ expanded: open }} onPress={onToggle} onLongPress={() => onStation(station)} testID={`stop-toggle-${at}`} style={{ flexDirection: 'row', gap: 10, padding: 14 }}>
        <StopDot number={String(station.number ?? at + 1)} state={station.state} size={24} />
        <View style={{ flex: 1 }}>
          <View style={{ flexDirection: 'row', flexWrap: 'wrap', alignItems: 'baseline', justifyContent: 'space-between', columnGap: 8 }}>
            <Text style={{ flexShrink: 1, fontSize: 16, lineHeight: 22, fontWeight: '600', color: p.ink }}>{station.name}</Text>
            <Text style={{ fontSize: 13, color: p.ink3 }}>{stationCount(view, station)}</Text>
          </View>
          {knows ? <Text style={[prose(false), { marginTop: 2, fontSize: 15, lineHeight: 21, color: p.ink2 }]}>{knows}</Text> : null}
        </View>
      </Pressable>
      {open ? station.units.map((unit) => <TextRow key={unit.id} view={view} unit={unit} onPress={() => onUnit(unit.id)} />) : null}
    </View>
  );
}

export function ReadingOrder(props: ReadingOrderProps) {
  const p = usePalette();
  const { view } = props;
  const [opened, setOpened] = useState<ReadonlySet<number>>(() => new Set(view.here === null ? [] : [view.here]));
  const toggle = (at: number) => {
    const next = new Set(opened);
    if (!next.delete(at)) next.add(at);
    setOpened(next);
  };
  return (
    <View testID="reading-order" style={{ width: '100%', maxWidth: 660, alignSelf: 'center' }}>
      <Text style={{ marginHorizontal: 4, marginBottom: 10, fontSize: 13, lineHeight: 18, color: p.ink3 }}>{approvedLine(view)}</Text>
      {view.stations.map((station, at) => (
        <Card key={station.id} {...props} station={station} at={at} open={opened.has(at)} onToggle={() => toggle(at)} />
      ))}
    </View>
  );
}
