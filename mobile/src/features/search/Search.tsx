// «Buscar en toda la obra» (P24): the field, the places with their numbers and the results by place; on the iPad the chosen one
// at the right, on the iPhone in a sheet. What it holds is the search session's, so it comes back as she left it. Nothing here
// replaces text or asks the AI.
import { router, useFocusEffect } from 'expo-router';
import { useCallback, useEffect, useRef, useState, type ComponentRef, type ReactNode } from 'react';
import { ScrollView, Text, View } from 'react-native';
import type { SearchResult } from '@engine/bindings';

import { es, fill } from '@ui/copy/es';
import { listKey } from '@ui/rules/search/search';
import type { FaceWork } from '@ui/rules/search/search-faces';
import { useSearch } from './search-context';
import { useSpace } from '../../space/space-context';
import { useWork } from '../../space/use-work';
import { tabs } from '../../copy/copy';
import type { Inside, SearchSession, SearchState } from './search-model';
import { SearchDetail } from './detail';
import { useFaceWork } from './faces';
import { SearchChips, SearchField } from './field';
import { ResultList, SearchResults } from './results';
import { SearchStates, type Health } from './states';
import { useTravel } from './use-travel';
import { WideBar } from '../../shell/bar';
import { NavBar, PhoneScreen } from '../../ui/phone';
import { usePanelPlacement } from '../../ui/side';
import { Detail } from '../../ui/wide';
import { usePalette } from '../../theme/palette';
import { useWide } from '../../ui/board';
import { prose } from '../../ui/kit';

const words = es.search;
/** How long after something came by a sync the chosen result is asked about again. */
const RECHECK_MS = 120;

interface PageProps {
  readonly session: SearchSession;
  readonly state: SearchState;
  readonly work: FaceWork;
  readonly order: string;
  /** The project's health, which another domain draws: the route hands it to the page. */
  readonly health: Health;
}

/** The result on screen is asked about when it is shown, and again when the work changes (E97). */
function useRecheck(session: SearchSession, result: SearchResult | null): void {
  const { arrivals, reading } = useSpace();
  const [visits, setVisits] = useState(0);
  useFocusEffect(useCallback(() => setVisits((count) => count + 1), []));
  const latest = useRef(result);
  latest.current = result;
  const ordinal = result?.ordinal ?? null;
  useEffect(() => {
    if (ordinal === null) return undefined;
    const timer = setTimeout(() => {
      if (latest.current) void session.recheck(latest.current);
    }, RECHECK_MS);
    return () => clearTimeout(timer);
  }, [session, ordinal, arrivals, reading, visits]);
}

/** A list that comes back at the height she left it. */
function Kept({ session, at, children, testID }: { session: SearchSession; at: string; children: ReactNode; testID: string }) {
  const wide = useWide();
  const list = useRef<ComponentRef<typeof ScrollView>>(null);
  const [start] = useState(() => session.scroll.get(at) ?? 0);
  return (
    <ScrollView
      ref={list}
      testID={testID}
      style={{ flex: 1 }}
      contentOffset={{ x: 0, y: start }}
      scrollEventThrottle={32}
      onScroll={(event) => void session.scroll.set(at, event.nativeEvent.contentOffset.y)}
      keyboardShouldPersistTaps="handled"
      keyboardDismissMode="on-drag"
      contentContainerStyle={{ paddingHorizontal: wide ? 32 : 16, paddingTop: wide ? 20 : 2, paddingBottom: 40 }}
    >
      <View style={{ width: '100%', maxWidth: 720, alignSelf: 'center' }}>{children}</View>
    </ScrollView>
  );
}

/** What the chips, the states and the results are, on both shapes. */
function Listing({ session, state, work, order, health, chosen, onPress }: PageProps & { chosen: number | null; onPress: (result: SearchResult) => void }) {
  const p = usePalette();
  const wide = useWide();
  const report = state.answer?.report;
  return (
    <>
      {wide ? <Text accessibilityRole="header" style={{ marginBottom: 16, ...prose(true, 32), fontSize: 32, lineHeight: 40, color: p.ink }}>{words.heading}</Text> : null}
      <SearchField session={session} state={state} focus={state.words === ''} />
      {report && report.counts.total > 0 && !state.failed ? <SearchChips session={session} state={state} report={report} /> : null}
      <SearchStates session={session} state={state} health={health} />
      <SearchResults session={session} state={state} work={work} order={order} chosen={chosen} onPress={onPress} />
    </>
  );
}

function useDetail({ session, state, work }: PageProps, result: SearchResult | null, onClose: (() => void) | undefined) {
  const { open } = useTravel();
  useRecheck(session, result);
  if (!result || !state.answer) return null;
  return (
    <SearchDetail
      key={result.ordinal}
      result={result}
      asked={state.answer.words}
      work={work}
      verdict={state.verdicts.get(result.ordinal) ?? null}
      onOpen={() => open(result)}
      onRemove={() => session.remove(result.ordinal)}
      onClose={onClose}
    />
  );
}

function WidePage(props: PageProps) {
  const { session, state } = props;
  const over = usePanelPlacement() === 'over';
  const [pressed, setPressed] = useState(false);
  const rows = session.listed(state);
  const chosen = rows.find((result) => result.ordinal === state.picked) ?? rows[0] ?? null;
  const press = (result: SearchResult) => {
    session.choose(result.ordinal);
    setPressed(true);
    session.remember();
  };
  // Where the column would cover the list it comes out only when she presses a result.
  const shown = over && !pressed ? null : chosen;
  const detail = useDetail(props, shown, over ? () => setPressed(false) : undefined);
  return (
    <Detail tone="paper" testID="search">
      <WideBar title={words.name} />
      <View style={{ flex: 1, flexDirection: 'row' }}>
        <Kept session={session} at="" testID="search-list">
          <Listing {...props} chosen={shown?.ordinal ?? null} onPress={press} />
        </Kept>
        {detail}
      </View>
    </Detail>
  );
}

/** One folded place in a list of its own (MovilBuscarNotas, «Cientos»). */
function GroupList({ session, work, inside, count, onPress }: PageProps & { inside: Inside; count: number; onPress: (result: SearchResult) => void }) {
  return (
    <Kept session={session} at={listKey(inside.area, inside.group)} testID="search-group-list">
      <ResultList session={session} work={work} chosen={null} onPress={onPress} area={inside.area} group={inside.group} count={count} />
    </Kept>
  );
}

function PhonePage(props: PageProps) {
  const { session, state } = props;
  const { inside, origin } = state;
  const press = (result: SearchResult) => {
    session.show(result.ordinal);
    session.remember();
  };
  const all = [...state.lists.values()].flat();
  const result = all.find((one) => one.ordinal === state.sheet && !state.removed.has(one.ordinal)) ?? null;
  const detail = useDetail(props, result, () => session.show(null));
  const count = inside ? (state.answer?.report.areas.find((area) => area.area === inside.area)?.groups.find((group) => group.id === inside.group)?.count ?? 0) : 0;
  const back = inside
    ? { label: words.strip.backShort, onPress: () => session.leaveGroup() }
    : { label: origin?.label ?? tabs.ramas, onPress: () => router.navigate(origin ? { pathname: origin.pathname as '/ramas', params: origin.params } : '/ramas') };
  return (
    <PhoneScreen testID="search">
      <NavBar back={back} title={<Title text={inside?.title ?? words.name} />} />
      {inside ? (
        <GroupList {...props} inside={inside} count={count} onPress={press} />
      ) : (
        <Kept session={session} at="" testID="search-list">
          <Listing {...props} chosen={null} onPress={press} />
        </Kept>
      )}
      {detail}
    </PhoneScreen>
  );
}

function Title({ text }: { text: string }) {
  const p = usePalette();
  return (
    <Text accessibilityRole="header" numberOfLines={1} maxFontSizeMultiplier={1.2} style={{ flexShrink: 1, maxWidth: 190, fontSize: 17, fontWeight: '600', color: p.ink }}>
      {text}
    </Text>
  );
}

export function Search({ health }: { health: Health }) {
  const wide = useWide();
  const { session, state } = useSearch();
  const { work, view } = useWork();
  const areas = state?.answer?.report.areas;
  const faces = useFaceWork(state?.answer?.words ?? '', areas?.some((area) => area.area === 'notebook') ?? false);
  if (!session || !state || !work) return <Detail tone="paper" testID="search" />;
  const props = { session, state, health, work: faces, order: fill(words.byTop, { plural: view?.types[0]?.plural ?? '' }) };
  return wide ? <WidePage {...props} /> : <PhonePage {...props} />;
}
