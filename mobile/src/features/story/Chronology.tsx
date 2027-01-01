// P17 Cronología: the episodes by the day they are dated, with the parts each holds and the threads it plants; or the parts in the
// order they are told. It reads the desktop's timeline and changes nothing.
import { router, useLocalSearchParams } from 'expo-router';
import { useState } from 'react';
import { ScrollView, Text, View, useWindowDimensions } from 'react-native';

import { es } from '@ui/copy/es';
import { approvedWord } from '@ui/rules/phrases';

import { useEngine } from '../../space/use-fresh';
import { useReads } from '../../space/use-reads';
import { useSpace } from '../../space/space-context';
import { datedEvents, rangeLine, storyBands, tellingGroups, type DatedEvent, type PartChip } from './chronology-model';
import { roots as copy, tabs } from '../../copy/copy';
import { shellFor } from '../../platform/layout';
import { attempt, readTimeline } from '../../space/roots-reads';
import { WideBar } from '../../shell/bar';
import { NavBar, PhoneScreen } from '../../ui/phone';
import { Detail } from '../../ui/wide';
import { usePalette } from '../../theme/palette';
import { SeasonsBody, useSeasons } from './chronology-seasons';
import { BarTitle, Seg } from '../../ui/roots-kit';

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

/** `.vm-pt`: a part as a pill, 30 points tall. `firm` is what it is called once it is no draft. */
function Chip({ chip, firm }: { chip: PartChip; firm: string }) {
  const p = usePalette();
  return (
    <View
      accessible
      accessibilityLabel={`${chip.label}, ${chip.state === 'pub' ? firm : copy.chronology.draft}`}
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

/** Parts beside each other: «publicada», or «aprobada» where the work comes out together. */
function Chips({ chips, work }: { chips: readonly PartChip[]; work: string }) {
  const nodes = useSpace().reading?.views[work]?.nodes;
  return chips.map((chip) => <Chip key={chip.id} chip={chip} firm={approvedWord(nodes?.find(({ id }) => id === chip.id)) ?? copy.chronology.published} />);
}

function Band({ label }: { label: string }) {
  const p = usePalette();
  return <Text style={{ marginTop: 14, marginBottom: 2, fontSize: 11, fontWeight: '600', letterSpacing: 0.44, textTransform: 'uppercase', color: p.moss }}>{label}</Text>;
}

/** An event dated by hand: its date at the scale of the axis, soft at the edges when it was said as «about». */
function Dated({ event }: { event: DatedEvent }) {
  const p = usePalette();
  return (
    <View testID={`dated-${event.name}`} style={{ flexDirection: 'row', alignItems: 'center', gap: 10, paddingVertical: 8, borderTopWidth: 1, borderTopColor: p.line }}>
      <Text style={{ width: 56, fontSize: 13, fontWeight: '600', color: p.ink2 }}>{event.mark}</Text>
      <View style={{ paddingHorizontal: 10, paddingVertical: 5, borderRadius: 8, borderWidth: 1, borderStyle: event.soft ? 'dashed' : 'solid', borderColor: p.line2, backgroundColor: event.soft ? 'transparent' : p.raised }}>
        <Text style={{ fontSize: 14, color: p.ink }}>{event.name}</Text>
      </View>
    </View>
  );
}

function Body({ order, onOrder, timeline, work }: { order: 'story' | 'telling'; onOrder: (order: 'story' | 'telling') => void; timeline: ReturnType<typeof useTimeline>; work: string }) {
  const p = usePalette();
  // A work with no days of its own has no axis: its roots' months are drawn instead (LibreCrono).
  const seasons = useSeasons(work, timeline?.supported === false);
  if (seasons) return <SeasonsBody seasons={seasons} work={work} byReading={order === 'telling'} onByReading={(by) => onOrder(by ? 'telling' : 'story')} />;
  return (
    <View testID="chronology-body">
      <Text style={{ marginHorizontal: 4, marginBottom: 10, fontSize: 13, lineHeight: 18, color: p.ink3 }}>{copy.chronology.lead}</Text>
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
        [
          ...datedEvents(timeline).map((event) => <Dated key={`dated-${event.key}`} event={event} />),
          ...storyBands(timeline).map((band) => (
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
                  <Chips chips={band.chips} work={work} />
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
          )),
        ]
      ) : (
        tellingGroups(timeline).map((group) => (
          <View key={group.key}>
            <Band label={group.label} />
            <View style={{ flexDirection: 'row', flexWrap: 'wrap', paddingVertical: 8, borderTopWidth: 1, borderTopColor: p.line }}>
              <Chips chips={group.chips} work={work} />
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

function useWorkId(): string {
  const { current } = useSpace();
  const { work } = useLocalSearchParams<{ work?: string }>();
  return work ?? current?.id ?? '';
}

export function ChronologyScreen() {
  const { width } = useWindowDimensions();
  const timeline = useTimeline();
  const params = useLocalSearchParams<{ order?: string }>();
  const [order, setOrder] = useState<'story' | 'telling'>(params.order === 'telling' ? 'telling' : 'story');
  const work = useWorkId();
  const body = <Body order={order} onOrder={setOrder} timeline={timeline} work={work} />;
  const p = usePalette();
  // The months are cards on the grey of a grouped page (iPhoneLibreCrono, iPadLibreCrono); a story's axis stays on paper.
  const grouped = timeline?.supported === false;
  if (shellFor(width) === 'sidebar') {
    return (
      <Detail tone={grouped ? 'window' : 'paper'} testID="cronologia">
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
    <PhoneScreen testID="cronologia" paper={!grouped}>
      <NavBar back={{ label: tabs.ramas, onPress: () => router.back() }} title={<BarTitle>{copy.chronologyTitle}</BarTitle>} />
      <ScrollView contentContainerStyle={{ paddingHorizontal: 16, paddingBottom: 16 }}>{body}</ScrollView>
    </PhoneScreen>
  );
}
