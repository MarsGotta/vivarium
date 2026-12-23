// Ramas: the tree of the open work. On the iPhone it is the screen; on the iPad it is the sidebar's list.
import { router, useGlobalSearchParams } from 'expo-router';
import { useMemo, useState } from 'react';
import { Pressable, Text, View } from 'react-native';

import { useSpace } from '../lib/space-context';
import { useSync } from '../lib/use-sync';
import { branches, sync as syncWords } from '../model/copy';
import { ancestorsOf, openAtStart, ramasModel, type BranchRow, type FollowCard } from '../model/ramas';
import { conflictOf } from '../model/sync';
import { usePalette } from '../theme/palette';
import { Icon } from '../ui/Icon';
import { Card, Eyebrow, Group, Row, Sec, prose } from '../ui/kit';
import { NavBar, PhoneBody, PhoneScreen } from '../shell/phone';
import { SideRow, SideSec } from '../shell/wide';
import { NoTree } from './NoTree';

/** What the «Seguir en…» card does: it opens the part she follows, when the engine says which one that is. */
function followed(follow: FollowCard, write: (row: Pick<BranchRow, 'id' | 'label'>) => void): (() => void) | undefined {
  const { branchId, title } = follow;
  return branchId ? () => write({ id: branchId, label: title }) : undefined;
}

/** «Hay que elegir», for a row whose text both devices changed. */
const markOf = (line: { readonly waits: boolean }) => (line.waits ? syncWords.mark : undefined);

/** The tree of the open work, and which of its branches are open. */
function useBranches() {
  const { reading, current } = useSpace();
  const { state } = useSync();
  const view = current && reading ? reading.views[current.id] : undefined;
  const resume = current && reading ? (reading.resumes[current.id] ?? null) : null;
  // The part she is writing in, when she is: its way down stays open and its row is the current one.
  const { part: writing } = useGlobalSearchParams<{ part?: string }>();
  // What she opened and closed, kept for each work: another one's branches are other ids.
  const work = current?.id ?? '';
  const [byWork, setToggled] = useState<ReadonlyMap<string, ReadonlySet<string>>>(new Map());
  const toggled = byWork.get(work);
  const open = useMemo(
    () => toggled ?? (view ? new Set([...openAtStart(view.nodes, resume), ...(writing ? ancestorsOf(view.nodes, writing) : [])]) : new Set<string>()),
    [toggled, view, resume, writing],
  );
  const model = useMemo(
    () => (view && current ? ramasModel(view, current, resume, open, (id) => conflictOf(state, current.id, id) !== undefined) : null),
    [view, current, resume, open, state],
  );
  const toggle = (row: BranchRow) => {
    const next = new Set(open);
    if (next.has(row.id)) next.delete(row.id);
    else next.add(row.id);
    setToggled(new Map(byWork).set(work, next));
  };
  /** Opens a part to write in it: the editor takes the document id the engine resolves. */
  const write = (row: Pick<BranchRow, 'id' | 'label'>) => {
    if (current) router.push({ pathname: '/escribir', params: { work: current.id, part: row.id, title: row.label } });
  };
  /** Opens one of the work's documents as a view. */
  const openDocument = (doc: 'outline' | 'zeed' | 'tone') => {
    if (current) router.push({ pathname: '/documento', params: { doc, work: current.id } });
  };
  return { model, toggle, write, writing, openDocument };
}

/** The part she follows, to go on from there. */
function Followed({ follow, write }: { follow: FollowCard | null; write: (row: Pick<BranchRow, 'id' | 'label'>) => void }) {
  const p = usePalette();
  if (!follow) return null;
  return (
    <Card wash onPress={followed(follow, write)} testID="follow" style={{ flexDirection: 'row', alignItems: 'center', gap: 12 }}>
      <View style={{ flex: 1 }}>
        <Eyebrow color={p.moss}>{follow.eyebrow}</Eyebrow>
        <Text style={[prose(), { fontSize: 20, lineHeight: 26, marginTop: 2, color: p.ink }]}>{follow.title}</Text>
        {follow.line ? <Text style={{ fontSize: 14, lineHeight: 21, marginTop: 4, color: p.ink2 }}>{follow.line}</Text> : null}
      </View>
      <Icon name="chevron-right" size={16} color={p.ink4} />
    </Card>
  );
}

/** The iPad's page while no part is open, beside the sidebar's list. */
export function BranchesPage() {
  const { model, write } = useBranches();
  return (
    <View style={{ width: '100%', maxWidth: 616, alignSelf: 'center', paddingHorizontal: 28, paddingTop: 12 }}>
      <NoTree />
      <Followed follow={model?.follow ?? null} write={write} />
    </View>
  );
}

export function PhoneBranches() {
  const p = usePalette();
  const { model, toggle, write, openDocument } = useBranches();
  return (
    <PhoneScreen testID="branches">
      <NavBar
        title={
          model ? (
            <Pressable
              testID="work-title"
              accessibilityRole="button"
              accessibilityLabel={model.title}
              onPress={() => router.push('/biblioteca')}
              style={{ flexDirection: 'row', alignItems: 'center', gap: 4 }}
            >
              <Text style={{ fontSize: 17, fontWeight: '600', color: p.ink }}>{model.title}</Text>
              <Icon name="chevron-down" size={14} color={p.ink} />
            </Pressable>
          ) : undefined
        }
      />
      <PhoneBody>
        <NoTree />
        <Followed follow={model?.follow ?? null} write={write} />
        {model && (model.outline || model.documents.length) ? (
          <Group style={{ marginTop: 14 }}>
            {model.outline ? (
              <Row
                icon="list-ordered"
                title={model.outline.name}
                detail={model.outline.meta}
                meta={markOf(model.outline)}
                warn={model.outline.waits}
                chevron="right"
                onPress={() => openDocument('outline')}
                testID="outline"
              />
            ) : null}
            {model.documents.map((document) => (
              <Row
                key={document.kind}
                icon={document.icon}
                title={document.name}
                meta={markOf(document)}
                warn={document.waits}
                chevron="right"
                onPress={() => openDocument(document.kind)}
                testID={`document-${document.kind}`}
              />
            ))}
          </Group>
        ) : null}
        {model ? (
          <>
            <Sec>{model.heading}</Sec>
            {model.rows.length === 0 ? <Text style={{ fontSize: 15, lineHeight: 21, paddingHorizontal: 4, color: p.ink3 }}>{branches.none}</Text> : null}
            <Group testID="branch-rows">
              {model.rows.map((row) => (
                <Row
                  key={row.id}
                  indent={row.depth === 0 ? undefined : row.depth === 1 ? 1 : 2}
                  strong={row.strong}
                  title={row.label}
                  meta={row.meta ?? undefined}
                  warn={row.waits}
                  chevron={row.container ? (row.open ? 'down' : 'right') : undefined}
                  onPress={row.container ? () => toggle(row) : () => write(row)}
                  testID={`row-${row.id}`}
                />
              ))}
            </Group>
          </>
        ) : null}
      </PhoneBody>
    </PhoneScreen>
  );
}

/** The sidebar's list in Ramas mode: «Escaleta», then the episodes and their parts. */
export function SidebarBranches() {
  const { model, toggle, write, writing, openDocument } = useBranches();
  if (!model) return null;
  return (
    <View testID="sidebar-branches">
      {model.outline ? (
        <SideRow
          icon="list-ordered"
          title={model.outline.name}
          mark={markOf(model.outline)}
          onPress={() => openDocument('outline')}
          testID="outline"
        />
      ) : null}
      {model.documents.map((document) => (
        <SideRow
          key={document.kind}
          icon={document.icon}
          title={document.name}
          mark={markOf(document)}
          onPress={() => openDocument(document.kind)}
          testID={`document-${document.kind}`}
        />
      ))}
      <SideSec>{model.heading}</SideSec>
      {model.rows.map((row) =>
        row.depth === 0 ? (
          <SideRow
            key={row.id}
            icon={row.container ? (row.open ? 'chevron-down' : 'chevron-right') : undefined}
            title={row.label}
            mark={markOf(row)}
            current={!row.container && row.id === writing}
            onPress={row.container ? () => toggle(row) : () => write(row)}
            testID={`row-${row.id}`}
          />
        ) : (
          <SideRow
            key={row.id}
            indent={row.depth === 1 ? 1 : 2}
            title={row.label}
            meta={row.container || row.waits ? undefined : (row.meta ?? undefined)}
            mark={markOf(row)}
            chevron={row.container ? (row.open ? 'down' : 'right') : undefined}
            current={!row.container && row.id === writing}
            onPress={row.container ? () => toggle(row) : () => write(row)}
            testID={`row-${row.id}`}
          />
        ),
      )}
    </View>
  );
}
