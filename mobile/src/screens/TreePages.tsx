// The Árbol of the open work: Semilla, Tono, Escaleta and Dónde estamos. On the iPhone they are the first group of Ramas; on the iPad
// they stay fixed over the sidebar's tabs, whichever tab is in sight.
import { router, useGlobalSearchParams, useSegments } from 'expo-router';
import { useMemo } from 'react';
import { View } from 'react-native';

import { useSpace } from '../lib/space-context';
import { useSync } from '../lib/use-sync';
import { sync, treePages as words } from '../model/copy';
import { conflictOf } from '../model/sync';
import { treePages, type TreePage, type TreePageKind } from '../model/tree-pages';
import { SideRow, SideSec } from '../shell/wide';
import { Group, Row, Sec } from '../ui/kit';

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

export function PhoneTreePages() {
  const { pages, open } = useTreePages();
  if (pages.length === 0) return null;
  return (
    <>
      <Sec>{words.title}</Sec>
      <Group testID="tree-pages">
        {pages.map((page) => (
          <Row key={page.kind} icon={page.icon} title={page.name} meta={page.meta ?? undefined} warn={page.waits} chevron="right" onPress={() => open(page)} testID={`tree-${page.kind}`} />
        ))}
      </Group>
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
  return (
    <View testID="side-tree" style={{ paddingHorizontal: 10, paddingBottom: 8 }}>
      {pages.length ? <SideSec first>{words.title}</SideSec> : null}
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
    </View>
  );
}
