// The Escaleta's forms (EscaletaEstados): a station's card (name, what it tells, the day it starts, duplicate, move and delete), a new
// thread with its strength station by station, and «Hilos que se ven».
import { useState } from 'react';
import { Alert, Pressable, Text, TextInput, View } from 'react-native';
import type { OutlineStation, OutlineView, ThreadAt } from '@engine/bindings';
import { agree, es, fill } from '@ui/copy/es';
import { nextStrength } from '@ui/rules/documents/outline-edit';
import { isIsoDate } from '@ui/rules/dates';

import { outlineCopy } from '../../../copy/outline-copy';
import { usePalette, type Palette } from '../../../theme/palette';
import { Icon } from '../../../ui/Icon';
import { Btn, Group, Row } from '../../../ui/kit';
import { Sheet } from './sheet';

const copy = es.outlineViews;

function field(p: Palette) {
  return { minHeight: 44, paddingHorizontal: 12, paddingVertical: 10, borderRadius: 10, backgroundColor: p.raised, color: p.ink, fontSize: 16 } as const;
}

function Field({ label, value, onChange, onEnd, testID, placeholder, multiline }: { label: string; value: string; onChange: (value: string) => void; onEnd: () => void; testID: string; placeholder?: string; multiline?: boolean }) {
  const p = usePalette();
  return (
    <View style={{ marginBottom: 14 }}>
      <Text style={{ marginBottom: 4, fontSize: 13, color: p.ink3 }}>{label}</Text>
      <TextInput testID={testID} accessibilityLabel={label} value={value} onChangeText={onChange} onBlur={onEnd} onSubmitEditing={onEnd} multiline={multiline} placeholder={placeholder} placeholderTextColor={p.ink3} style={field(p)} />
    </View>
  );
}

export interface StationActions {
  readonly save: (changed: { name?: string; summary?: string; day?: string }) => void;
  readonly duplicate: () => void;
  readonly move: (kind: 'up' | 'down') => void;
  readonly remove: () => void;
}

export function StationSheet({ view, station, actions, onClose }: { view: OutlineView; station: OutlineStation; actions: StationActions; onClose: () => void }) {
  const [name, setName] = useState(station.name);
  const [summary, setSummary] = useState(station.summary);
  const [day, setDay] = useState(station.from ?? '');
  // Only a field that changed is written, so leaving one as it was never rewrites it.
  const saveAll = () => {
    const changed = {
      ...(name !== station.name ? { name } : {}),
      ...(summary !== station.summary ? { summary } : {}),
      ...(day !== (station.from ?? '') && isIsoDate(day) ? { day } : {}),
    };
    if (Object.keys(changed).length > 0) actions.save(changed);
  };
  const leave = (then: () => void) => () => {
    then();
    onClose();
  };
  const confirmRemove = () =>
    Alert.alert(fill(es.branchDelete.titleElsewhere, { place: station.heading }), agree(es.branchDelete.body, view.stationType.gender), [
      { text: copy.cancel, style: 'cancel' },
      { text: copy.remove, style: 'destructive', onPress: leave(actions.remove) },
    ]);
  return (
    <Sheet title={copy.editStation.replace('{noun}', view.stationType.noun)} testID="station-sheet" onClose={leave(saveAll)}>
      <Field label={copy.stationName} value={name} onChange={setName} onEnd={saveAll} testID="station-name" />
      <Field label={copy.stationSummary} value={summary} onChange={setSummary} onEnd={saveAll} testID="station-summary" multiline />
      <Field label={copy.stationStarts} value={day} onChange={setDay} onEnd={saveAll} testID="station-day" placeholder={outlineCopy.dayHint} />
      <Group>
        <Row title={copy.duplicate} onPress={leave(actions.duplicate)} testID="station-duplicate" />
        <Row title={copy.moveBefore} onPress={leave(() => actions.move('up'))} testID="station-before" />
        <Row title={copy.moveAfter} onPress={leave(() => actions.move('down'))} testID="station-after" />
        <Row title={copy.remove} warn onPress={confirmRemove} testID="station-remove" />
      </Group>
    </Sheet>
  );
}

/** A new thread: its name, and a press on each station where it is. One press it shows, two it weighs, three it is a key moment. */
export function ThreadSheet({ view, onAdd, onClose }: { view: OutlineView; onAdd: (name: string, marks: ThreadAt[]) => void; onClose: () => void }) {
  const p = usePalette();
  const [name, setName] = useState('');
  const [strengths, setStrengths] = useState<Readonly<Record<string, number>>>({});
  const add = () => {
    const marks = Object.entries(strengths)
      .filter(([, strength]) => strength > 0)
      .map(([station, strength]) => ({ station, strength }));
    onAdd(name.trim(), marks);
    onClose();
  };
  return (
    <Sheet title={copy.addThread} testID="thread-sheet" onClose={onClose}>
      <Field label={copy.threadName} value={name} onChange={setName} onEnd={() => undefined} testID="thread-name" />
      <Text style={{ marginBottom: 8, fontSize: 14, color: p.ink2 }}>{fill(agree(copy.threadWhere, view.stationType.gender), { stations: view.stationType.plural })}</Text>
      <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 8, marginBottom: 16 }}>
        {view.stations.map((station, at) => {
          const strength = strengths[station.id] ?? 0;
          const size = 6 + strength * 3;
          return (
            <Pressable
              key={station.id}
              testID={`thread-at-${at}`}
              accessibilityRole="button"
              accessibilityLabel={fill(copy.threadAt, { station: station.heading, word: strength ? (view.markWords[strength - 1] ?? '') : copy.threadNowhere })}
              onPress={() => setStrengths({ ...strengths, [station.id]: nextStrength(strength) })}
              style={{ minWidth: 48, minHeight: 52, borderRadius: 10, backgroundColor: p.raised, alignItems: 'center', justifyContent: 'center', gap: 4 }}
            >
              <Text style={{ fontSize: 13, color: p.ink2 }}>{station.number ?? at + 1}</Text>
              <View style={{ height: 16, justifyContent: 'center' }}>
                {strength ? <View style={{ width: size, height: size, borderRadius: size / 2, backgroundColor: p.moss }} /> : null}
              </View>
            </Pressable>
          );
        })}
      </View>
      <Btn wide variant="secondary" label={copy.addThread} disabled={!name.trim()} onPress={add} testID="thread-add" />
    </Sheet>
  );
}

export function LinesSheet({ view, shown, onToggle, onAdd, onClose }: { view: OutlineView; shown: readonly number[]; onToggle: (root: string) => void; onAdd: () => void; onClose: () => void }) {
  const p = usePalette();
  return (
    <Sheet title={copy.threadsLabel} testID="lines-sheet" onClose={onClose}>
      <Group>
        {view.lines.map((line, at) => (
          <Row key={line.root} title={line.name} detail={line.kind} trailing={shown.includes(at) ? <Icon name="check" size={20} color={p.moss} /> : undefined} onPress={() => onToggle(line.root)} testID={`line-${at}`} />
        ))}
        {view.threadType ? <Row title={copy.addThread} icon="plus" onPress={onAdd} testID="line-add" /> : null}
      </Group>
    </Sheet>
  );
}
