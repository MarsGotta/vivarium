// Raíces: the world of the work. On the iPhone the tab lists it; on the iPad the sidebar does, with the roots under their types.
import { router, useGlobalSearchParams, useSegments } from 'expo-router';
import { useMemo, useState } from 'react';
import { TextInput, View } from 'react-native';
import type { RootType } from '@engine/bindings';

import { useCatalogue } from '../lib/use-roots';
import { useSpace } from '../lib/space-context';
import { roots as copy, tabs } from '../model/copy';
import { documentRoute, rootsList, type RootsListModel, type TypeRow, type ViewRow } from '../model/roots-list';
import { NewRoot } from './NewRoot';
import { NavBar, LargeTitle, PhoneBody, PhoneScreen } from '../shell/phone';
import { Detail, SideRow, SideSec } from '../shell/wide';
import { NoTree } from './NoTree';
import { usePalette } from '../theme/palette';
import { Icon } from '../ui/Icon';
import { Group, Row, Sec } from '../ui/kit';

/** `.vm-search`: the field that filters the roots by name and alias. */
export function SearchField({ value, onChange, compact, placeholder = copy.search }: { value: string; onChange: (text: string) => void; compact?: boolean; placeholder?: string }) {
  const p = usePalette();
  return (
    <View
      style={{
        flexDirection: 'row',
        alignItems: 'center',
        gap: 8,
        height: compact ? 36 : 38,
        marginHorizontal: compact ? 2 : 0,
        marginTop: compact ? 2 : 0,
        marginBottom: compact ? 6 : 0,
        paddingHorizontal: 10,
        borderRadius: 10,
        backgroundColor: p.sunk,
      }}
    >
      <Icon name="search" size={compact ? 16 : 17} color={p.ink3} />
      <TextInput
        testID="roots-search"
        accessibilityLabel={placeholder}
        value={value}
        onChangeText={onChange}
        placeholder={placeholder}
        placeholderTextColor={p.ink3}
        autoCorrect={false}
        autoCapitalize="none"
        clearButtonMode="while-editing"
        style={{ flex: 1, padding: 0, fontSize: compact ? 15 : 16, color: p.ink }}
      />
    </View>
  );
}

/** Where a row of the list leads. */
function open(workId: string, view: ViewRow['id']): void {
  const pathname = view === 'map' ? '/mapa' : view === 'chronology' ? '/cronologia' : '/canon';
  router.push({ pathname, params: { work: workId } });
}

/** Opens one of the work's documents (the Semilla or the Tono) with Raíces as the way back, which says «Raíces» in its bar. */
export function openDocument(workId: string, kind: 'zeed' | 'tone'): void {
  router.push(documentRoute(workId, kind));
}

export function openRoot(workId: string, rootId: string): void {
  router.push({ pathname: '/raiz', params: { work: workId, root: rootId } });
}

function useRootsList(query: string): { model: RootsListModel | null; workId: string | null; types: readonly RootType[] } {
  const { catalogue, canon, workId } = useCatalogue();
  const { reading, current } = useSpace();
  const view = current && reading ? reading.views[current.id] : undefined;
  const model = useMemo(() => (catalogue ? rootsList(catalogue, view, canon, query) : null), [catalogue, view, canon, query]);
  return { model, workId, types: catalogue?.types ?? [] };
}

/** The iPad's detail while no root is open: the paper, or that there are no trees. */
export function RootsPage() {
  return (
    <Detail tone="paper" testID="raices">
      <View style={{ height: 50 }} />
      <NoTree />
    </Detail>
  );
}

export function PhoneRoots() {
  const [query, setQuery] = useState('');
  const { model, workId, types } = useRootsList(query);
  const [adding, setAdding] = useState(false);
  return (
    <PhoneScreen testID="raices">
      <NavBar />
      <LargeTitle>{tabs.raices}</LargeTitle>
      <PhoneBody>
        <NoTree />
        {workId ? <SearchField value={query} onChange={setQuery} /> : null}
        {model && workId ? (
          <>
            {model.docs.length ? (
              <>
                <Sec>{copy.work}</Sec>
                <Group testID="roots-docs">
                  {model.docs.map((doc) => (
                    <Row key={doc.id} icon={doc.icon} title={doc.name} chevron="right" onPress={() => openDocument(workId, doc.kind)} testID={`doc-${doc.icon}`} />
                  ))}
                </Group>
              </>
            ) : null}
            {model.views.length ? (
              <>
                <Sec>{copy.views}</Sec>
                <Group testID="roots-views">
                  {model.views.map((row) => (
                    <Row
                      key={row.id}
                      icon={row.icon}
                      title={row.label}
                      meta={row.meta ?? undefined}
                      chevron="right"
                      onPress={() => open(workId, row.id)}
                      testID={`view-${row.id}`}
                    />
                  ))}
                </Group>
              </>
            ) : null}
            {types.length ? (
              <Sec more={copy.add} onMore={() => setAdding(true)} testID="add-root">
                {copy.source}
              </Sec>
            ) : null}
            {model.types.length ? (
              <>
                <Group testID="roots-types">
                  {model.types.map((row) => (
                    <Row
                      key={row.id}
                      icon={row.icon}
                      title={row.label}
                      meta={String(row.count)}
                      chevron="right"
                      onPress={() => router.push({ pathname: '/tipo', params: { work: workId, type: row.id } })}
                      testID={`type-${row.id}`}
                    />
                  ))}
                </Group>
              </>
            ) : null}
          </>
        ) : null}
      </PhoneBody>
      {workId ? <NewRoot key={workId} work={workId} types={types} visible={adding} onClose={() => setAdding(false)} onCreated={(id) => openRoot(workId, id)} /> : null}
    </PhoneScreen>
  );
}

/** The roots of one type, as the iPhone lists them when its row is pressed. */
export function PhoneType({ type }: { type: string }) {
  const { model, workId } = useRootsList('');
  const row = model?.types.find((item) => item.id === type);
  return (
    <PhoneScreen testID="tipo">
      <NavBar back={{ label: tabs.raices, onPress: () => router.back() }} />
      <LargeTitle>{row?.label ?? ''}</LargeTitle>
      <PhoneBody>
        {row && workId ? (
          <Group testID="type-roots">
            {row.roots.map((root) => (
              <Row key={root.id} title={root.name} chevron="right" onPress={() => openRoot(workId, root.id)} testID={`root-${root.id}`} />
            ))}
          </Group>
        ) : null}
      </PhoneBody>
    </PhoneScreen>
  );
}

/** The sidebar's list in Raíces mode. */
export function SidebarRoots() {
  const [query, setQuery] = useState('');
  const { model, workId } = useRootsList(query);
  const { root: current, type: shownType } = useGlobalSearchParams<{ root?: string; type?: string }>();
  const [toggled, setToggled] = useState<ReadonlyMap<string, boolean>>(new Map());
  const segment = useSegments().at(-1) ?? '';
  const here = segment === 'mapa' ? 'map' : segment === 'cronologia' ? 'chronology' : segment === 'canon' ? 'canon' : '';
  if (!model || !workId) return null;
  const isOpen = (row: TypeRow): boolean => toggled.get(row.id) ?? (row.open || row.roots.some((item) => item.id === current) || query.trim() !== '');
  return (
    <View testID="sidebar-roots">
      <SearchField value={query} onChange={setQuery} compact />
      {model.docs.length ? <SideSec>{copy.work}</SideSec> : null}
      {model.docs.map((doc) => (
        <SideRow key={doc.id} icon={doc.icon} title={doc.name} onPress={() => openDocument(workId, doc.kind)} testID={`doc-${doc.icon}`} />
      ))}
      {model.views.length ? <SideSec>{copy.views}</SideSec> : null}
      {model.views.map((row) => (
        <SideRow
          key={row.id}
          icon={row.icon}
          title={row.label}
          meta={row.meta ?? undefined}
          current={here === row.id}
          onPress={() => open(workId, row.id)}
          testID={`view-${row.id}`}
        />
      ))}
      {model.types.length ? <SideSec>{copy.source}</SideSec> : null}
      {model.types.map((row) => (
        <View key={row.id}>
          <SideRow
            icon={row.icon}
            title={row.label}
            meta={String(row.count)}
            current={shownType === row.id}
            onPress={() => setToggled(new Map(toggled).set(row.id, !isOpen(row)))}
            testID={`type-${row.id}`}
          />
          {isOpen(row)
            ? row.roots.map((root) => (
                <SideRow key={root.id} indent={1} title={root.name} current={root.id === current} onPress={() => openRoot(workId, root.id)} testID={`root-${root.id}`} />
              ))
            : null}
        </View>
      ))}
    </View>
  );
}

