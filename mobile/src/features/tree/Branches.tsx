// Ramas: the tree of the open work. On the iPhone it is the screen, with the Árbol first; on the iPad it is the sidebar's list.
import { es } from '@ui/copy/es';
import { router, useGlobalSearchParams } from 'expo-router';
import { useMemo, useState } from 'react';
import { Pressable, Text, View } from 'react-native';

import { useCloud } from '../cloud/cloud-context';
import { openPart } from '../../space/routes';
import { useSpace } from '../../space/space-context';
import { askedBranches } from '../cloud/cloud-model';
import { useSync } from '../phone/use-sync';
import { useLaunchStep } from '../../platform/launch-step';
import { branches, sync as syncWords, tabs } from '../../copy/copy';
import { ancestorsOf } from '@ui/rules/tree/tree';
import { openAtStart, ramasModel, type BranchRow, type FollowCard } from './ramas';
import { conflictOf } from '../phone/sync';
import { usePalette } from '../../theme/palette';
import { Icon } from '../../ui/Icon';
import { Card, Eyebrow, Group, Row, Sec, prose } from '../../ui/kit';
import { Magnifier } from '../search/magnifier';
import { NavBar, PhoneBody, PhoneScreen } from '../../ui/phone';
import { SideRow, SideSec } from '../../ui/wide';
import { NoTree } from '../library/NoTree';
import { AddToRamas } from './ramas-add';
import { EditRows } from './ramas-edit';
import { PhoneTreePages } from './TreePages';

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
    if (current) openPart(current.id, row.id, row.label);
  };
  return { model, toggle, write, writing };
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
  const { model, toggle, write, writing } = useBranches();
  const asked = useAsked();
  const [editing, setEditing] = useState(false);
  useLaunchStep('edit-branches', () => setEditing(true));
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
              style={{ flexShrink: 1, flexDirection: 'row', alignItems: 'center', gap: 4 }}
            >
              <Text numberOfLines={1} maxFontSizeMultiplier={1.2} style={{ flexShrink: 1, fontSize: 17, fontWeight: '600', color: p.ink }}>{model.title}</Text>
              <Icon name="chevron-down" size={14} color={p.ink} />
            </Pressable>
          ) : undefined
        }
        actions={
          <>
            <Magnifier from={{ label: tabs.ramas, pathname: '/ramas' }} />
            {model ? <AddToRamas around={writing ?? model.follow?.branchId ?? null} /> : null}
          </>
        }
      />
      <PhoneBody>
        <NoTree />
        <Followed follow={model?.follow ?? null} write={write} />
        <PhoneTreePages />
        {model ? (
          <>
            <Sec more={model.rows.length ? (editing ? branches.done : branches.edit) : undefined} onMore={() => setEditing(!editing)} testID="edit-branches">{model.heading}</Sec>
            {model.rows.length === 0 ? <Text style={{ fontSize: 15, lineHeight: 21, paddingHorizontal: 4, color: p.ink3 }}>{branches.none}</Text> : null}
            {editing ? <EditRows rows={model.rows} toggle={toggle} /> : <Group testID="branch-rows">
              {model.rows.map((row) => (
                <Row
                  key={row.id}
                  indent={row.depth === 0 ? undefined : row.depth === 1 ? 1 : 2}
                  strong={row.strong}
                  title={row.label}
                  meta={asked.has(row.id) ? es.cloud.twoVersions : (row.meta ?? undefined)}
                  metaIcon={asked.has(row.id) ? 'git-compare' : undefined}
                  warn={row.waits}
                  chevron={row.container ? (row.open ? 'down' : 'right') : undefined}
                  onPress={row.container ? () => toggle(row) : () => write(row)}
                  testID={`row-${row.id}`}
                />
              ))}
            </Group>}
          </>
        ) : null}
      </PhoneBody>
    </PhoneScreen>
  );
}

/** The branches of the open work where the copy waits for her to choose between two versions. */
function useAsked(): ReadonlySet<string> {
  const { current } = useSpace();
  const { status } = useCloud();
  return askedBranches(status, current?.id ?? '');
}

/** The sidebar's list in the Ramas tab: the branches of the tree and what they hold. */
export function SidebarBranches() {
  const { model, toggle, write, writing } = useBranches();
  const asked = useAsked();
  if (!model) return null;
  return (
    <View testID="sidebar-branches">
      <SideSec>{model.heading}</SideSec>
      {model.rows.map((row) =>
        row.depth === 0 ? (
          <SideRow
            key={row.id}
            icon={row.container ? (row.open ? 'chevron-down' : 'chevron-right') : undefined}
            title={row.label}
            meta={asked.has(row.id) ? es.cloud.twoVersions : undefined}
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
            meta={asked.has(row.id) ? es.cloud.twoVersions : row.container || row.waits ? undefined : (row.meta ?? undefined)}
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
