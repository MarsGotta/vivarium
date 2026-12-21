// Cuaderno: «Dónde estamos» on top, then the work's memory (Decisiones, Revisiones) and its follow-up (Entregas, Métricas). On the iPad the
// same rows are the sidebar's list in Cuaderno mode.
import { router } from 'expo-router';
import { Text, View, useWindowDimensions } from 'react-native';

import { useRead } from '../lib/use-read';
import { useWork } from '../lib/use-work';
import { nowSeconds, zoneSeconds } from '../model/clock';
import { decisionCount, unitOf, whereCard } from '../model/cuaderno';
import { shellFor } from '../model/layout';
import { notebook } from '../model/notebook-copy';
import { Detail, SideRow, SideSec } from '../shell/wide';
import { LargeTitle, NavBar, PhoneBody, PhoneScreen } from '../shell/phone';
import { usePalette } from '../theme/palette';
import { Card, Eyebrow, Group, Row, Sec, prose } from '../ui/kit';
import type { Notebook, WhereWeAreView } from '@engine/bindings';

export type NotebookPage = 'donde' | 'decisiones' | 'entregas' | 'metricas';

/** What the Cuaderno shows of the tree she is in: «Dónde estamos» and how many decisions the notebook holds. */
export function useCuaderno() {
  const { space, work, view } = useWork();
  const where = useRead<WhereWeAreView>(
    space && work ? () => JSON.parse(space.whereWeAreView(work.id, nowSeconds(), zoneSeconds())) as WhereWeAreView : null,
    [space, work?.id],
  );
  const book = useRead<Notebook>(space && work ? () => JSON.parse(space.notebook(work.id)) as Notebook : null, [space, work?.id]);
  return {
    /** Whether she is in a tree: with none there is nothing to show of its notebook. */
    hasWork: work !== null,
    card: where.value ? whereCard(where.value, view ? unitOf(view) : null) : null,
    decisions: book.value ? decisionCount(book.value) : null,
    /** Opens «Dónde estamos» as a view. */
    openWhere: () => {
      if (work) router.push({ pathname: '/documento', params: { doc: 'whereWeAre', work: work.id } });
    },
  };
}

function PhoneCuaderno() {
  const p = usePalette();
  const { hasWork, card, decisions, openWhere } = useCuaderno();
  // With no tree there is no notebook to open: the title stays and nothing is drawn under it.
  if (!hasWork) {
    return (
      <PhoneScreen testID="cuaderno">
        <NavBar />
        <LargeTitle>{notebook.title}</LargeTitle>
        <PhoneBody>{null}</PhoneBody>
      </PhoneScreen>
    );
  }
  return (
    <PhoneScreen testID="cuaderno">
      <NavBar />
      <LargeTitle>{notebook.title}</LargeTitle>
      <PhoneBody>
        {card ? (
 // The card opens the page of «Dónde estamos», which is the work's document drawn as a view.
          <Card wash onPress={openWhere} testID="where-card" style={{ flexDirection: 'row', alignItems: 'center', gap: 12 }}>
            <View style={{ flex: 1 }}>
              <Eyebrow color={p.moss}>{card.eyebrow}</Eyebrow>
              <Text style={[prose(), { fontSize: 20, lineHeight: 26, marginTop: 4, color: p.ink }]}>{card.title}</Text>
              {card.line ? <Text style={{ fontSize: 14, lineHeight: 21, marginTop: 4, color: p.ink2 }}>{card.line}</Text> : null}
            </View>
          </Card>
        ) : null}
        <Sec>{notebook.memory}</Sec>
        <Group>
          <Row icon="flag" title={notebook.decisions} meta={decisions === null ? undefined : String(decisions)} chevron="right" onPress={() => router.push('/decisiones')} testID="open-decisions" />
          <Row icon="history" title={notebook.revisions} chevron="right" inert testID="open-revisions" />
        </Group>
        <Sec>{notebook.tracking}</Sec>
        <Group>
          <Row icon="calendar-days" title={notebook.deliveries} chevron="right" onPress={() => router.push('/entregas')} testID="open-deliveries" />
          <Row icon="chart-column" title={notebook.metrics} chevron="right" onPress={() => router.push('/metricas')} testID="open-metrics" />
        </Group>
      </PhoneBody>
    </PhoneScreen>
  );
}

/** The iPad's detail while no page of the Cuaderno is open: the paper, as the other modes' empty detail is. */
function WideCuaderno() {
  return (
    <Detail tone="paper" testID="cuaderno">
      <View style={{ height: 50 }} />
    </Detail>
  );
}

export function Cuaderno() {
  const { width } = useWindowDimensions();
  return shellFor(width) === 'sidebar' ? <WideCuaderno /> : <PhoneCuaderno />;
}

/** The sidebar's list in Cuaderno mode: «Dónde estamos · hoy», then the two groups of pages. */
export function SidebarNotebook({ current }: { current: string }) {
  const { hasWork, decisions, openWhere } = useCuaderno();
  if (!hasWork) return <View testID="sidebar-notebook" />;
  return (
    <View testID="sidebar-notebook">
      <SideRow icon="map-pin" title={notebook.where.row} meta={notebook.where.today} current={current === 'documento'} onPress={openWhere} testID="side-where" />
      <SideSec>{notebook.memory}</SideSec>
      <SideRow icon="flag" title={notebook.decisions} meta={decisions === null ? undefined : String(decisions)} current={current === 'decisiones'} onPress={() => router.navigate('/decisiones')} testID="side-decisions" />
      <SideRow icon="history" title={notebook.revisions} inert testID="side-revisions" />
      <SideSec>{notebook.tracking}</SideSec>
      <SideRow icon="calendar-days" title={notebook.deliveries} current={current === 'entregas'} onPress={() => router.navigate('/entregas')} testID="side-deliveries" />
      <SideRow icon="chart-column" title={notebook.metrics} current={current === 'metricas'} onPress={() => router.navigate('/metricas')} testID="side-metrics" />
    </View>
  );
}

