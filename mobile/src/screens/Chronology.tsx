// P17 Cronología: the episodes by the day they are dated, with the parts each holds and the threads it plants; or the parts in the
// order they are told. It reads the desktop's timeline and changes nothing.
import { router, useLocalSearchParams } from 'expo-router';
import { useState } from 'react';
import { ScrollView, Text, View, useWindowDimensions } from 'react-native';

import { es } from '@ui/copy/es';

import { useEngine } from '../lib/use-fresh';
import { useReads } from '../lib/use-roots';
import { useSpace } from '../lib/space-context';
import { rangeLine, storyBands, tellingGroups, type PartChip } from '../model/chronology';
import { roots as copy } from '../model/copy';
import { shellFor } from '../model/layout';
import { attempt, readTimeline } from '../model/roots-reads';
import { WideBar } from '../shell/bar';
import { NavBar, PhoneScreen } from '../shell/phone';
import { Detail } from '../shell/wide';
import { usePalette } from '../theme/palette';
import { BarTitle, Seg } from '../ui/roots-kit';

/** `.vv-st`: the form says the state: full when published, half when a draft. */
function StateDot({ state }: { state: PartChip['state'] }) {
  const p = usePalette();
  return (
    <View style={{ width: 9, height: 9, borderRadius: 4.5, borderWidth: 1.5, borderColor: p.ink3, overflow: 'hidden', flexDirection: 'row' }}>
      <View style={{ flex: 1, backgroundColor: p.ink3 }} />
      <View style={{ flex: 1, backgroundColor: state === 'pub' ? p.ink3 : 'transparent' }} />
    </View>
  );
}

/** `.vm-pt`: a part as a pill, 30 points tall. */
function Chip({ chip }: { chip: PartChip }) {
  const p = usePalette();
  return (
    <View
      accessibilityLabel={`${chip.label}, ${chip.state === 'pub' ? 'publicada' : 'borrador'}`}
      style={{
        flexDirection: 'row',
        alignItems: 'center',
        gap: 6,
        height: 30,
        paddingHorizontal: 10,
        marginRight: 6,
        marginBottom: 6,
        borderRadius: 8,
        backgroundColor: chip.state === 'pub' ? p.raised : 'transparent',
        boxShadow: chip.state === 'pub' ? `0 0 0 1px ${p.line}` : `inset 0 0 0 1.5px ${p.line2}`,
      }}
    >
      <StateDot state={chip.state} />
      <Text style={{ fontSize: 14, color: p.ink }}>{chip.label}</Text>
    </View>
  );
}

function Band({ label }: { label: string }) {
  const p = usePalette();
  return <Text style={{ marginTop: 14, marginBottom: 2, fontSize: 11, fontWeight: '600', letterSpacing: 0.44, textTransform: 'uppercase', color: p.moss }}>{label}</Text>;
}

function Body({ order, onOrder, timeline }: { order: 'story' | 'telling'; onOrder: (order: 'story' | 'telling') => void; timeline: ReturnType<typeof useTimeline> }) {
  const p = usePalette();
  return (
    <View testID="chronology-body">
      <Seg
        options={[
          { id: 'story' as const, label: es.timeline.story },
          { id: 'telling' as const, label: es.timeline.telling },
        ]}
        value={order}
        onChange={onOrder}
        label={es.timeline.order}
        testID="chronology-order"
      />
      {!timeline ? (
        <Text style={{ marginTop: 20, color: p.ink3 }}>{copy.chronology.unsupported}</Text>
      ) : order === 'story' ? (
        storyBands(timeline).map((band) => (
          <View key={band.key}>
            <Band label={band.label} />
            <View style={{ flexDirection: 'row', gap: 10, paddingVertical: 8, borderTopWidth: 1, borderTopColor: p.line }}>
              {/* `.vm-day`: a 56 point column for the day, and the weekday under it in `small`. */}
              <View style={{ width: 56 }}>
                <Text style={{ fontSize: 13, fontWeight: '600', color: p.ink2 }}>{band.day ?? copy.chronology.notDated}</Text>
                {band.weekday ? <Text style={{ fontSize: 11, color: p.ink3 }}>{band.weekday}</Text> : null}
              </View>
              <View style={{ flex: 1 }}>
                <View style={{ flexDirection: 'row', flexWrap: 'wrap' }}>
                  {band.chips.map((chip) => (
                    <Chip key={chip.id} chip={chip} />
                  ))}
                </View>
                {band.notes.map((note) => (
                  <View key={note} style={{ flexDirection: 'row', alignItems: 'center', gap: 6, marginTop: 2 }}>
                    <View style={{ width: 8, height: 8, borderRadius: 4, backgroundColor: p.hilo[1] }} />
                    <Text style={{ fontSize: 13, color: p.ink2 }}>{note}</Text>
                  </View>
                ))}
              </View>
            </View>
          </View>
        ))
      ) : (
        tellingGroups(timeline).map((group) => (
          <View key={group.key}>
            <Band label={group.label} />
            <View style={{ flexDirection: 'row', flexWrap: 'wrap', paddingVertical: 8, borderTopWidth: 1, borderTopColor: p.line }}>
              {group.chips.map((chip) => (
                <Chip key={chip.id} chip={chip} />
              ))}
            </View>
          </View>
        ))
      )}
    </View>
  );
}

function useTimeline() {
  const reads = useReads();
  const { current } = useSpace();
  const { work } = useLocalSearchParams<{ work?: string }>();
  const id = work ?? current?.id ?? '';
  return useEngine(() => (reads && id ? attempt(() => readTimeline(reads, id)) : null), [reads, id]);
}

export function ChronologyScreen() {
  const { width } = useWindowDimensions();
  const timeline = useTimeline();
  const params = useLocalSearchParams<{ order?: string }>();
  const [order, setOrder] = useState<'story' | 'telling'>(params.order === 'telling' ? 'telling' : 'story');
  const body = <Body order={order} onOrder={setOrder} timeline={timeline} />;
  const p = usePalette();
  if (shellFor(width) === 'sidebar') {
    return (
      <Detail tone="paper" testID="cronologia">
        <WideBar title={copy.chronologyTitle}>
          {timeline ? <Text style={{ fontSize: 15, color: p.ink3 }}>{rangeLine(timeline) ?? ''}</Text> : null}
        </WideBar>
        <ScrollView contentContainerStyle={{ paddingHorizontal: 28, paddingBottom: 24 }}>
          <View style={{ maxWidth: 760 }}>{body}</View>
        </ScrollView>
      </Detail>
    );
  }
  return (
    <PhoneScreen testID="cronologia" paper>
      <NavBar back={{ label: 'Raíces', onPress: () => router.back() }} title={<BarTitle>{copy.chronologyTitle}</BarTitle>} />
      <ScrollView contentContainerStyle={{ paddingHorizontal: 16, paddingBottom: 16 }}>{body}</ScrollView>
    </PhoneScreen>
  );
}
