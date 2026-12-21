// Métricas (P13): what the engine counted in the text, as shapes: bars of mentions, the roots that have not appeared for a while, and the
// rhythm of a part's sentences. Counted by code on the phone, never scored and never asked of a model.
import { router, useLocalSearchParams } from 'expo-router';
import { useState } from 'react';
import { Text, View } from 'react-native';

import { useRead } from '../lib/use-read';
import { useWork } from '../lib/use-work';
import { craftRows, dormantRows, latestRhythm, mentionBars, type Rhythm } from '../model/metrics';
import { metricsCopy, notebook } from '../model/notebook-copy';
import { usePalette } from '../theme/palette';
import { Foot, Group, Row, Sec } from '../ui/kit';
import { Page, Quiet, Seg } from '../ui/page';
import { fill } from '@ui/copy/es';
import type { WorkMetrics } from '@engine/bindings';

type Tab = 'roots' | 'craft';

/** The icons a root of the engine may carry that the phone draws; any other is the box of a thing. */
const ROOT_ICONS: readonly string[] = ['user', 'map-pin', 'spool', 'package'];
const iconOf = (name: string): string => (ROOT_ICONS.includes(name) ? name : 'package');

/** `.vm-bars`: a bar for each root, as long as its share of the most named one. */
function Bars({ report }: { report: WorkMetrics }) {
  const p = usePalette();
  const bars = mentionBars(report.roots);
  return (
    <View testID="mention-bars" style={{ gap: 10, paddingVertical: 14, paddingHorizontal: 16 }}>
      {bars.map((bar) => (
        <View key={bar.id} accessibilityLabel={`${bar.name}, ${bar.count}`} style={{ flexDirection: 'row', alignItems: 'center', gap: 10 }}>
          <Text numberOfLines={1} style={{ width: 90, fontSize: 14, color: p.ink }}>
            {bar.name}
          </Text>
          <View style={{ flex: 1 }}>
            <View style={{ width: `${bar.width}%`, height: 10, borderRadius: 5, backgroundColor: p.moss3 }} />
          </View>
          <Text style={{ width: 34, textAlign: 'right', fontSize: 14, color: p.ink3, fontVariant: ['tabular-nums'] }}>{bar.count}</Text>
        </View>
      ))}
    </View>
  );
}

/** `.vm-ritmo`: one bar for each paragraph; the stretch the engine found flat takes the quieter thread. */
function RhythmBars({ rhythm }: { rhythm: Rhythm }) {
  const p = usePalette();
  return (
    <View accessibilityRole="image" accessibilityLabel={metricsCopy.rhythmLabel} style={{ height: 60, flexDirection: 'row', alignItems: 'flex-end', gap: 3, paddingTop: 12, paddingHorizontal: 16, paddingBottom: 4 }}>
      {rhythm.bars.map((bar, at) => (
        <View key={at} style={{ flex: 1, height: `${bar.height}%`, borderRadius: 2, backgroundColor: bar.flat ? p.hilo[1] : p.hilo[2] }} />
      ))}
    </View>
  );
}

function RhythmCard({ rhythm }: { rhythm: Rhythm }) {
  return (
    <Group>
      <RhythmBars rhythm={rhythm} />
      {rhythm.note ? <Foot style={{ marginTop: 4, marginHorizontal: 16, marginBottom: 12 }}>{rhythm.note}</Foot> : <View style={{ height: 8 }} />}
    </Group>
  );
}

function RootsTab({ report }: { report: WorkMetrics }) {
  const dormant = dormantRows(report);
  const rhythm = latestRhythm(report);
  return (
    <>
      <Sec first>{metricsCopy.mentions}</Sec>
      <Group>
        <Bars report={report} />
      </Group>
      <Sec>{metricsCopy.dormant}</Sec>
      {dormant.length > 0 ? (
        <Group>
          {dormant.map((row) => (
            <Row key={row.id} icon={iconOf(row.icon)} title={row.name} meta={row.meta} testID={`dormant-${row.id}`} />
          ))}
        </Group>
      ) : (
        <Foot>{metricsCopy.noDormant}</Foot>
      )}
      {rhythm ? (
        <>
          <Sec>{fill(metricsCopy.rhythm, { part: rhythm.part })}</Sec>
          <RhythmCard rhythm={rhythm} />
        </>
      ) : null}
    </>
  );
}

function CraftTab({ report }: { report: WorkMetrics }) {
  const rows = craftRows(report);
  const flat = rows.filter((row) => row.note);
  return (
    <>
      <Sec first>{metricsCopy.parts}</Sec>
      {rows.map((row) => (
        <View key={row.part} style={{ marginBottom: 12 }}>
          <Sec>{row.part}</Sec>
          <RhythmCard rhythm={row} />
          <Foot>{[fill(metricsCopy.dialogue, { n: String(row.dialogue) }), row.repeats].filter(Boolean).join(' · ')}</Foot>
        </View>
      ))}
      <Sec>{metricsCopy.flatStretches}</Sec>
      {flat.length > 0 ? (
        <Group>
          {flat.map((row) => (
            <Row key={row.part} title={row.part} detail={row.note ?? undefined} />
          ))}
        </Group>
      ) : (
        <Foot>{metricsCopy.flatNone}</Foot>
      )}
      <Sec>{metricsCopy.crutch}</Sec>
      {report.crutchWords.length > 0 ? (
        <Group>
          {report.crutchWords.map((word) => (
            <Row key={word} title={word} />
          ))}
        </Group>
      ) : (
        <Foot>{metricsCopy.crutchNone}</Foot>
      )}
    </>
  );
}

export function Metrics() {
  const { space, work } = useWork();
  const { tab: asked } = useLocalSearchParams<{ tab?: string }>();
  const [tab, setTab] = useState<Tab>(asked === 'craft' ? 'craft' : 'roots');
  const read = useRead<WorkMetrics>(space && work ? () => JSON.parse(space.workMetrics(work.id)) as WorkMetrics : null, [space, work?.id]);
  const report = read.value;
  const empty = report !== null && report.roots.every((root) => root.count === 0) && report.parts.every((part) => part.craft.rhythm.length === 0);
  return (
    <Page testID="metrics" title={notebook.metrics} back={{ label: notebook.back, onPress: () => router.navigate('/cuaderno') }} max={680}>
      <Seg
        options={[
          { value: 'roots', label: metricsCopy.roots },
          { value: 'craft', label: metricsCopy.craft },
        ]}
        value={tab}
        onChange={setTab}
        label={notebook.metrics}
      />
      {report ? (
        empty ? (
          <Quiet>{metricsCopy.empty}</Quiet>
        ) : tab === 'roots' ? (
          <RootsTab report={report} />
        ) : (
          <CraftTab report={report} />
        )
      ) : read.failed ? (
        <Quiet>{notebook.failed}</Quiet>
      ) : null}
    </Page>
  );
}
