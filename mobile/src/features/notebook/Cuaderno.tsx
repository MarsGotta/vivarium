// Cuaderno: the work's memory (Decisiones, Revisiones, Notas) and its follow-up (Métricas). On the iPad they are the sidebar's list in the Cuaderno
// tab, without Métricas, which is always in the bar over the detail.
import { Redirect, router } from 'expo-router';
import { View, useWindowDimensions } from 'react-native';

import { useRead } from '../../space/use-read';
import { useWork } from '../../space/use-work';
import { tabs } from '../../copy/copy';
import { decisionCount } from './cuaderno-model';
import { shellFor } from '../../platform/layout';
import { notebook } from '../../copy/notebook-copy';
import { WideBar } from '../../shell/bar';
import { Detail, SideRow, SideSec } from '../../ui/wide';
import { Magnifier } from '../search/magnifier';
import { LargeTitle, NavBar, PhoneBody, PhoneScreen } from '../../ui/phone';
import { NoTree } from '../library/NoTree';
import { Group, Row, Sec } from '../../ui/kit';
import { DatumGap } from '../../ui/skeletons';
import type { Notebook } from '@engine/bindings';

/** How many entries of a kind the notebook holds; nothing until it is read, or when there are none. */
const countOf = (book: Notebook | null, kind: string): string | undefined => {
  const count = book?.sections.find((section) => section.kind === kind)?.entries.length;
  return count ? String(count) : undefined;
};

/** What the Cuaderno shows of the tree she is in: how many entries the notebook holds. */
export function useCuaderno() {
  const { space, work } = useWork();
  const id = work?.id;
  const book = useRead<Notebook>(() => (space && id !== undefined ? JSON.parse(space.notebook(id)) as Notebook : undefined), [space, id]);
  return {
    /** Whether she is in a tree: with none there is nothing to show of its notebook. */
    hasWork: work !== null,
    decisions: book.value ? decisionCount(book.value) : null,
    revisions: countOf(book.value, 'revision'),
    notes: countOf(book.value, 'note'),
    /** What stands for that count until the notebook is read: only the datum waits, never the row. */
    waiting: book.value === null && !book.failed,
  };
}

function PhoneCuaderno() {
  const { hasWork, decisions, revisions, notes, waiting } = useCuaderno();
  // With no tree there is no notebook to open: the title stays, and what is said under it is that.
  if (!hasWork) {
    return (
      <PhoneScreen testID="cuaderno">
        <NavBar actions={<Magnifier from={{ label: tabs.cuaderno, pathname: '/cuaderno' }} />} />
        <LargeTitle>{notebook.title}</LargeTitle>
        <PhoneBody>
          <NoTree />
        </PhoneBody>
      </PhoneScreen>
    );
  }
  return (
    <PhoneScreen testID="cuaderno">
      <NavBar actions={<Magnifier from={{ label: tabs.cuaderno, pathname: '/cuaderno' }} />} />
      <LargeTitle>{notebook.title}</LargeTitle>
      <PhoneBody>
        <Sec first>{notebook.memory}</Sec>
        <Group>
          <Row icon="flag" title={notebook.decisions} meta={decisions === null ? undefined : String(decisions)} trailing={waiting ? <DatumGap /> : undefined} chevron="right" onPress={() => router.push('/decisiones')} testID="open-decisions" />
          <Row icon="history" title={notebook.revisions} meta={revisions} chevron="right" onPress={() => router.push('/revisiones')} testID="open-revisions" />
          <Row icon="sticky-note" title={notebook.notes} meta={notes} chevron="right" onPress={() => router.push('/notas')} testID="open-notes" />
        </Group>
        <Sec>{notebook.tracking}</Sec>
        <Group>
          <Row icon="chart-column" title={notebook.metrics} chevron="right" onPress={() => router.push('/metricas')} testID="open-metrics" />
        </Group>
      </PhoneBody>
    </PhoneScreen>
  );
}

/**
 * The iPad has no page of its own for the Cuaderno: its list is the sidebar. Coming here, by a link or because the window grew, opens
 * the list's first page, never an empty paper. With no trees, that is what it says.
 */
function WideCuaderno() {
  const { hasWork } = useCuaderno();
  if (hasWork) return <Redirect href="/decisiones" />;
  return (
    <Detail tone="paper" testID="cuaderno">
      <WideBar title="" />
      <NoTree />
    </Detail>
  );
}

export function Cuaderno() {
  const { width } = useWindowDimensions();
  return shellFor(width) === 'sidebar' ? <WideCuaderno /> : <PhoneCuaderno />;
}

/** The sidebar's list in the Cuaderno tab. */
export function SidebarNotebook({ current }: { current: string }) {
  const { hasWork, decisions, waiting } = useCuaderno();
  if (!hasWork) return <View testID="sidebar-notebook" />;
  return (
    <View testID="sidebar-notebook">
      <SideSec>{notebook.memory}</SideSec>
      <SideRow icon="flag" title={notebook.decisions} meta={decisions === null ? undefined : String(decisions)} trailing={waiting ? <DatumGap sidebar /> : undefined} current={current === 'decisiones'} onPress={() => router.navigate('/decisiones')} testID="side-decisions" />
      <SideRow icon="history" title={notebook.revisions} current={current === 'revisiones'} onPress={() => router.navigate('/revisiones')} testID="side-revisions" />
      <SideRow icon="sticky-note" title={notebook.notes} current={current === 'notas'} onPress={() => router.navigate('/notas')} testID="side-notes" />
    </View>
  );
}
