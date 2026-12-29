// The Árbol of the open work: Semilla, Tono, Escaleta and Dónde estamos. On the iPhone they are the first group of Ramas; on the iPad
// they stay fixed over the sidebar's tabs, whichever tab is in sight.
import { router, useGlobalSearchParams, useSegments } from 'expo-router';
import { useMemo } from 'react';
import { Pressable, Text, View, useWindowDimensions } from 'react-native';

import { useSpace } from '../lib/space-context';
import { useSync } from '../lib/use-sync';
import { sync, treePages as words } from '../model/copy';
import { conflictOf } from '../model/sync';
import { treePages, type TreePage, type TreePageKind } from '../model/tree-pages';
import { SideRow, SideSec } from '../shell/wide';
import { usePalette } from '../theme/palette';
import { Icon } from '../ui/Icon';
import { Group, Sec } from '../ui/kit';
import { SideVistas, VistasNotice, phoneVistasRows, useVistas } from './Vistas';

/** Opens one of the pages as a view. */
export function openTreePage(work: string, kind: TreePageKind): void {
  router.push({ pathname: '/documento', params: { doc: kind, work } });
}

function useTreePages(): { pages: readonly TreePage[]; open: (page: TreePage) => void } {
  const { reading, current } = useSpace();
  const { state } = useSync();
  const view = current && reading ? reading.views[current.id] : undefined;
  const work = current?.id ?? '';
  const pages = useMemo(() => (view ? treePages(view, (id) => conflictOf(state, work, id) !== undefined) : []), [view, state, work]);
  return { pages, open: (page) => openTreePage(work, page.kind) };
}

/** The four pages in two columns (MovilLibre «El Árbol en el iPhone»): an icon and a name. One column at the larger text sizes. */
function PageGrid({ pages, open }: { pages: readonly TreePage[]; open: (page: TreePage) => void }) {
  const p = usePalette();
  const single = useWindowDimensions().fontScale > 1.3;
  return (
    <View style={{ flexDirection: 'row', flexWrap: 'wrap' }}>
      {pages.map((page, at) => (
        <Pressable
          key={page.kind}
          testID={`tree-${page.kind}`}
          accessibilityRole="button"
          accessibilityLabel={[page.name, page.waits ? sync.mark : null].filter(Boolean).join(', ')}
          onPress={() => open(page)}
          style={({ pressed }) => ({
            width: single ? '100%' : '50%',
            minHeight: 44,
            paddingVertical: 10,
            paddingHorizontal: 12,
            flexDirection: 'row',
            alignItems: 'center',
            gap: 8,
            borderColor: p.line,
            borderTopWidth: at >= (single ? 1 : 2) ? 1 : 0,
            borderLeftWidth: !single && at % 2 === 1 ? 1 : 0,
            backgroundColor: pressed ? p.sunk : 'transparent',
          })}
        >
          <Icon name={page.icon} size={20} color={p.moss} />
          <View style={{ flex: 1 }}>
            <Text style={{ fontSize: 17, lineHeight: 22, color: p.ink }}>{page.name}</Text>
            {page.waits ? <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{sync.mark}</Text> : null}
          </View>
          {page.waits ? <View style={{ width: 8, height: 8, borderRadius: 4, backgroundColor: p.warn }} /> : null}
        </Pressable>
      ))}
    </View>
  );
}

export function PhoneTreePages() {
  const { pages, open } = useTreePages();
  const vistas = useVistas();
  const p = usePalette();
  if (pages.length === 0 && vistas.count === 0) return null;
  return (
    <>
      <Sec>{words.title}</Sec>
      <Group testID="tree-pages">
        {pages.length ? <PageGrid pages={pages} open={open} /> : null}
        {phoneVistasRows(vistas)}
      </Group>
      <VistasNotice vistas={vistas} />
    </>
  );
}

/** The page of the Árbol that is open beside the sidebar, by the route. */
function useOpenPage(): string | null {
  const { doc } = useGlobalSearchParams<{ doc?: string }>();
  return useSegments().at(-1) === 'documento' ? (doc ?? null) : null;
}

export function SideTreePages() {
  const { pages, open } = useTreePages();
  const here = useOpenPage();
  const vistas = useVistas();
  return (
    <View testID="side-tree" style={{ paddingHorizontal: 10, paddingBottom: 8 }}>
      {pages.length || vistas.count ? <SideSec first>{words.title}</SideSec> : null}
      {pages.map((page) => (
        <SideRow
          key={page.kind}
          icon={page.icon}
          title={page.name}
          // The board gives the sidebar only «hoy»: how far the Escaleta has come is for the iPhone's row, which has the room.
          meta={page.kind === 'whereWeAre' && !page.waits ? (page.meta ?? undefined) : undefined}
          mark={page.waits ? sync.mark : undefined}
          current={here === page.kind}
          onPress={() => open(page)}
          testID={`tree-${page.kind}`}
        />
      ))}
      <SideVistas vistas={vistas} />
      <VistasNotice vistas={vistas} />
    </View>
  );
}
