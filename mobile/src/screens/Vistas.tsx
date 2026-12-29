// «Vistas» of the Árbol (iPhoneRamas): the pages that join branches and roots, folded into one row that says how many there are,
// and the notice that says once that one has appeared. The rules and the words are the Mac's.
import { router, useSegments } from 'expo-router';
import { useCallback, useEffect, useState } from 'react';
import { Pressable, Text, View } from 'react-native';

import type { ViewKind, WorkViews } from '@engine/bindings';
import { es } from '@ui/copy/es';
import { VIEW_ICONS, viewName, viewNewsWords, viewRows } from '@ui/rules/work-views';

import { useReads } from '../lib/use-roots';
import { useSpace } from '../lib/space-context';
import { useEngine } from '../lib/use-fresh';
import { roots as words } from '../model/copy';
import { attempt } from '../model/roots-reads';
import { SideRow } from '../shell/wide';
import { usePalette } from '../theme/palette';
import { IconButton, Row } from '../ui/kit';

const ROUTES: Readonly<Record<ViewKind, '/cronologia' | '/quien-sabe' | '/canon' | '/entregas'>> = {
  chronology: '/cronologia',
  discoveries: '/quien-sabe',
  material: '/canon',
  calendar: '/entregas',
};

/** How long the notice stays before it goes by itself, as long as the Mac's. */
const NOTICE_MS = 8000;

function openView(work: string, view: ViewKind): void {
  router.push({ pathname: ROUTES[view], params: { work } });
}

/** What the tree she is in has to show in «Vistas»; null with no tree, or when it cannot be read. */
export function useWorkViews(): { views: WorkViews | null; work: string | null } {
  const reads = useReads();
  const { current } = useSpace();
  const work = current?.id ?? null;
  const views = useEngine(() => (reads && work ? attempt(() => JSON.parse(reads.workViews(work)) as WorkViews) : null), [reads, work]);
  return { views, work };
}

interface Notice {
  readonly view: ViewKind;
  readonly text: string;
}

/** The line, its rows and its notice: what the Árbol of the iPhone and of the iPad draw. */
export function useVistas() {
  const reads = useReads();
  const { views, work } = useWorkViews();
  const [chosen, setChosen] = useState<{ work: string; open: boolean } | null>(null);
  const [notice, setNotice] = useState<(Notice & { work: string }) | null>(null);
  const segment = useSegments().at(-1) ?? '';
  const current = (Object.keys(ROUTES) as ViewKind[]).find((kind) => ROUTES[kind] === `/${segment}`) ?? null;
  const shown = views?.shown ?? [];
  const materialName = views?.materialName ?? '';
  const open = chosen && chosen.work === work ? chosen.open : (views?.open ?? false);

  const news = views?.news ?? null;
  const said = news ? viewNewsWords(news, materialName) : null;
  useEffect(() => {
    if (!news || !said || !work || !reads) return;
    setNotice({ work, view: news.view, text: said });
    attempt(() => reads.rememberViews(work, undefined, true));
  }, [said, work, reads]);
  useEffect(() => {
    if (!notice) return;
    const timer = setTimeout(() => setNotice(null), NOTICE_MS);
    return () => clearTimeout(timer);
  }, [notice]);

  const toggle = useCallback(() => {
    if (!work || !reads) return;
    setChosen({ work, open: !open });
    attempt(() => reads.rememberViews(work, !open, false));
  }, [work, reads, open]);
  const see = useCallback(() => {
    if (!notice) return;
    setNotice(null);
    openView(notice.work, notice.view);
  }, [notice]);

  return {
    count: shown.length,
    open,
    current,
    toggle,
    rows: viewRows(shown, open, current).map((kind) => ({
      kind,
      name: viewName(kind, materialName),
      icon: VIEW_ICONS[kind],
      meta: kind === 'material' ? (views?.materialCount ?? undefined) : undefined,
      press: () => (work ? openView(work, kind) : undefined),
    })),
    notice: notice && notice.work === work ? notice : null,
    see,
    dismiss: () => setNotice(null),
  };
}

type Vistas = ReturnType<typeof useVistas>;

/** The rows of the line inside the Árbol's group on the iPhone. */
export function phoneVistasRows(vistas: Vistas) {
  if (vistas.count === 0) return [];
  return [
    <Row key="vistas" title={es.navigator.views} meta={String(vistas.count)} chevron={vistas.open ? 'down' : 'right'} onPress={vistas.toggle} testID="vistas" />,
    ...vistas.rows.map((row) => <Row key={row.kind} indent={1} icon={row.icon} title={row.name} meta={row.meta} chevron="right" onPress={row.press} testID={`view-${row.kind}`} />),
  ];
}

export function SideVistas({ vistas }: { vistas: Vistas }) {
  if (vistas.count === 0) return null;
  return (
    <>
      <SideRow icon={vistas.open ? 'chevron-down' : 'chevron-right'} title={es.navigator.views} meta={String(vistas.count)} onPress={vistas.toggle} testID="vistas" />
      {vistas.rows.map((row) => (
        <SideRow key={row.kind} indent={1} icon={row.icon} title={row.name} meta={row.meta} current={vistas.current === row.kind} onPress={row.press} testID={`view-${row.kind}`} />
      ))}
    </>
  );
}

export function VistasNotice({ vistas }: { vistas: Vistas }) {
  const p = usePalette();
  const { notice } = vistas;
  if (!notice) return null;
  return (
    <View testID="view-notice" accessibilityLiveRegion="polite" style={{ flexDirection: 'row', alignItems: 'center', gap: 4, marginTop: 8, paddingLeft: 14, paddingRight: 6, minHeight: 48, borderRadius: 14, backgroundColor: p.ink }}>
      <Text style={{ flex: 1, fontSize: 15, color: p.window }}>{notice.text}</Text>
      <Pressable accessibilityRole="button" accessibilityLabel={es.navigator.see} hitSlop={8} onPress={vistas.see} testID="view-notice-see" style={{ padding: 8 }}>
        <Text style={{ fontSize: 15, fontWeight: '600', color: p.window }}>{es.navigator.see}</Text>
      </Pressable>
      <IconButton name="x" label={words.map.close} color={p.window} onPress={vistas.dismiss} testID="view-notice-close" />
    </View>
  );
}
