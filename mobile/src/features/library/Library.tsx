// P2 Biblioteca (`iPhoneBiblioteca`, `iPadBiblioteca`): her trees with what each is at, in the order she chose; the ones she put away;
// «Nuevo árbol», which opens P3, with the conversations left half way; and «Importar árbol», which lists the folders of her space.
import { KiButton } from '@kimen/react-native/ki-button';
import { KiIcon } from '@kimen/react-native/ki-icon';
import { KiProgress } from '@kimen/react-native/ki-progress';
import { router } from 'expo-router';
import { useState } from 'react';
import { Pressable, ScrollView, Text, View, useWindowDimensions } from 'react-native';

import { es, fill } from '@ui/copy/es';
import { markdownLine } from '@ui/rules/markdown';
import { shortPlannedLine } from '@ui/rules/publishing/planned';
import { cardState, followingLine, resumeLabel, stateOf, treeLine, archivedLine } from '@ui/rules/library/library';
import type { LibraryOrder, TreeDraft } from '@engine/bindings';

import { useHub } from '../phone/hub-context';
import { openPart } from '../../space/routes';
import { useTreeDrafts } from './new-tree/use-new-tree';
import { useLibrary, type LibraryActions } from './use-library';
import { useSpace } from '../../space/space-context';
import { useSync } from '../phone/use-sync';
import { library, tabs } from '../../copy/copy';
import { fullRow, shellFor } from '../../platform/layout';
import { firstCopyLine } from '../phone/sync';
import { shelfOf, type Shelf } from './library-model';
import type { WorkSummary } from '../../platform/payload';
import { draftLine } from './new-tree/new-tree';
import { usePalette } from '../../theme/palette';
import '../../ui/icons';
import { Btn, Card, Eyebrow, Group, IconButton, Row, prose } from '../../ui/kit';
import { Icon } from '../../ui/Icon';
import { NoticeBar } from '../../ui/board';
import { StateName } from '../../ui/state-glyph';
import type { Spot } from '../../ui/sheet';
import { LibraryGaps } from '../../ui/skeletons';
import { Detail } from '../../ui/wide';
import { LargeTitle, NavBar, PhoneBody, PhoneScreen } from '../../ui/phone';
import { AddTree } from './AddTree';
import { LibraryOverlay, type Open } from './library-actions';
import { useLaunchStep } from '../../platform/launch-step';

type Show = (open: Open | null) => void;
type Press = { nativeEvent: { pageX: number; pageY: number } };

const spot = (event: Press | undefined): Spot => ({ x: event?.nativeEvent.pageX ?? 0, y: event?.nativeEvent.pageY ?? 0 });

function useTrees(apart: boolean, order: LibraryOrder) {
  const { reading, choose } = useSpace();
  const works = reading?.works ?? [];
  const open = (id: string) => {
    choose(id);
    router.navigate('/ramas');
  };
  /** «Seguir en …»: the part she follows, ready to write. */
  const resume = (work: WorkSummary) => {
    const follow = reading?.resumes[work.id]?.follow;
    if (!follow) return open(work.id);
    choose(work.id);
    openPart(work.id, follow.branchId, work.followed?.short ?? work.title);
  };
  return { works, shelf: shelfOf(works, order, apart), ready: reading !== null, open, resume };
}

/** «Ya tiene texto. Pasar a En curso»: it proposes, and only she changes the state. */
function Begun({ work, actions }: { work: WorkSummary; actions: LibraryActions }) {
  const p = usePalette();
  if (!work.begun) return null;
  return (
    <View style={{ flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', columnGap: 6 }}>
      <Text style={{ fontSize: 14, lineHeight: 19, color: p.ink2 }}>{es.library.begun}</Text>
      <Pressable testID={`begin-${work.id}`} accessibilityRole="button" hitSlop={{ top: 12, bottom: 12 }} onPress={() => actions.setState(work, 'writing')}>
        <Text style={{ fontSize: 14, lineHeight: 19, fontWeight: '600', color: p.moss }}>{es.library.begunAction}</Text>
      </Pressable>
    </View>
  );
}

function Delivery({ work, size }: { work: WorkSummary; size: number }) {
  const p = usePalette();
  if (!work.nextPlanned) return null;
  return <Text style={{ fontSize: size, lineHeight: size + 5, color: p.ink3 }}>{shortPlannedLine(work.nextPlanned)}</Text>;
}

/** `.lb`: one tree of the iPhone's list. The row opens it and its «…» says what it is at and what else can be done. */
function TreeRow({ work, first, actions, open, show }: { work: WorkSummary; first: boolean; actions: LibraryActions; open: (id: string) => void; show: Show }) {
  const p = usePalette();
  const state = stateOf(work);
  const line = treeLine(work, true);
  return (
    <View style={{ paddingVertical: 14, paddingHorizontal: 16, gap: 4, borderTopWidth: first ? 0 : 1, borderTopColor: p.line }}>
      <Pressable testID={`tree-${work.id}`} accessibilityRole="button" accessibilityLabel={[work.title, es.library.states[state].name, line].filter(Boolean).join(', ')} onPress={() => open(work.id)} style={{ gap: 4 }}>
        <Text style={[prose(), { paddingRight: 44, fontSize: 20, lineHeight: 26, color: p.ink }]}>{work.title}</Text>
        <StateName state={state} />
        {line ? <Text style={{ fontSize: 14, lineHeight: 19, color: p.ink3 }}>{line}</Text> : null}
        <Delivery work={work} size={14} />
      </Pressable>
      <Begun work={work} actions={actions} />
      <View style={{ position: 'absolute', right: 4, top: 12 }}>
        <IconButton name="ellipsis" label={library.treeActions} color={p.ink2} onPress={() => show({ kind: 'tree', id: work.id })} testID={`tree-more-${work.id}`} />
      </View>
    </View>
  );
}

function TreeList({ works, actions, open, show }: { works: readonly WorkSummary[]; actions: LibraryActions; open: (id: string) => void; show: Show }) {
  const p = usePalette();
  if (works.length === 0) return null;
  return (
    <View style={{ borderRadius: 12, backgroundColor: p.raised, overflow: 'hidden' }}>
      {works.map((work, index) => (
        <TreeRow key={work.id} work={work} first={index === 0} actions={actions} open={open} show={show} />
      ))}
    </View>
  );
}

/** `.lb-g`: the heading of the trees at one state. */
function GroupHead({ state }: { state: ReturnType<typeof stateOf> }) {
  const p = usePalette();
  return (
    <View accessibilityRole="header" style={{ flexDirection: 'row', marginTop: 18, marginBottom: 6, marginHorizontal: 4 }}>
      <StateName state={state} color={p.ink2} />
    </View>
  );
}

/** «Tus árboles | Archivados» and, at its side, how they are ordered. */
function Tabs({ archived, tab, pick, count }: { archived: number; tab: Tab; pick: (tab: Tab) => void; count: boolean }) {
  const p = usePalette();
  const names: Readonly<Record<Tab, string>> = {
    trees: es.library.trees,
    archived: count && archived > 0 ? fill(es.library.archived, { n: String(archived) }) : fill(es.library.archived, { n: '' }).replace(/[\s·]+$/, ''),
  };
  return (
    <View accessibilityRole="tablist" accessibilityLabel={es.library.which} style={{ flexDirection: 'row', padding: 2, borderRadius: 9, backgroundColor: p.sunk }}>
      {(['trees', 'archived'] as const).map((each) => (
        <Pressable
          key={each}
          testID={`which-${each}`}
          accessibilityRole="tab"
          accessibilityState={{ selected: tab === each }}
          accessibilityLabel={names[each]}
          hitSlop={{ top: 6, bottom: 6 }}
          onPress={() => pick(each)}
          style={{ flexGrow: count ? 0 : 1, minHeight: 32, paddingHorizontal: 22, alignItems: 'center', justifyContent: 'center', borderRadius: 7, backgroundColor: tab === each ? p.raised : 'transparent' }}
        >
          <Text style={{ fontSize: 13, fontWeight: tab === each ? '600' : '500', color: tab === each ? p.ink : p.ink2 }}>{names[each]}</Text>
        </Pressable>
      ))}
    </View>
  );
}

type Tab = 'trees' | 'archived';

/** The ones she put away: still whole in their folder, to recover or to delete. */
function Archived({ works, actions, show }: { works: readonly WorkSummary[]; actions: LibraryActions; show: Show }) {
  const p = usePalette();
  if (works.length === 0) {
    return (
      <View testID="none-archived" style={{ alignItems: 'center', gap: 6, paddingVertical: 32, paddingHorizontal: 16 }}>
        <Icon name="archive" size={24} color={p.ink3} />
        <Text accessibilityRole="header" style={{ fontSize: 17, fontWeight: '600', color: p.ink, textAlign: 'center' }}>{es.library.noneArchived}</Text>
        <Text style={{ fontSize: 15, lineHeight: 21, color: p.ink3, textAlign: 'center' }}>{es.library.noneArchivedNote}</Text>
      </View>
    );
  }
  return (
    <View style={{ gap: 10 }}>
      <Text style={{ marginHorizontal: 4, fontSize: 14, lineHeight: 20, color: p.ink3 }}>{es.library.archivedNote}</Text>
      <View style={{ borderRadius: 12, backgroundColor: p.raised, overflow: 'hidden', boxShadow: `0 0 0 1px ${p.line}` }}>
        {works.map((work, index) => (
          <View key={work.id} testID={`archived-${work.id}`} style={{ paddingVertical: 14, paddingHorizontal: 16, gap: 4, borderTopWidth: index === 0 ? 0 : 1, borderTopColor: p.line }}>
            <Text style={[prose(), { fontSize: 20, lineHeight: 26, color: p.ink }]}>{work.title}</Text>
            <Text style={{ fontSize: 14, lineHeight: 19, color: p.ink3 }}>{treeLine(work, true)}</Text>
            <Text style={{ fontSize: 14, lineHeight: 19, color: p.ink3 }}>{archivedLine(work)}</Text>
            <View style={{ flexDirection: 'row', gap: 8, marginTop: 6 }}>
              <Btn small variant="secondary" label={es.library.recover} onPress={() => actions.recover(work)} testID={`recover-${work.id}`} />
              <Btn small variant="quiet" label={es.library.remove} onPress={() => show({ kind: 'remove', id: work.id })} testID={`remove-${work.id}`} />
            </View>
          </View>
        ))}
      </View>
    </View>
  );
}

/** A tree's card on the iPad: what it is at and its «…» above its name. */
function TreeCard({ work, actions, open, show, width }: { work: WorkSummary; actions: LibraryActions; open: (id: string) => void; show: Show; width: number | undefined }) {
  const p = usePalette();
  const line = treeLine(work, false);
  const following = followingLine(work);
  return (
    <View style={{ width, minHeight: 118, paddingVertical: 16, paddingHorizontal: 18, gap: 6, borderRadius: 14, borderWidth: 1, borderColor: p.line, backgroundColor: p.raised }}>
      <CardHead work={work} show={show} />
      <Pressable testID={`tree-${work.id}`} accessibilityRole="button" accessibilityLabel={[work.title, line, following].filter(Boolean).join(', ')} onPress={() => open(work.id)} style={{ gap: 4 }}>
        <Text style={[prose(), { fontSize: 21, lineHeight: 28, color: p.ink }]}>{work.title}</Text>
        <Text style={{ fontSize: 12, lineHeight: 18, color: p.ink3 }}>{[line, following].filter(Boolean).join('\n')}</Text>
        <Delivery work={work} size={12} />
      </Pressable>
      <Begun work={work} actions={actions} />
    </View>
  );
}

/** The state, which opens the states, and «…», which opens what else can be done. */
function CardHead({ work, show, line }: { work: WorkSummary; show: Show; line?: string }) {
  const p = usePalette();
  const state = stateOf(work);
  return (
    <View style={{ flexDirection: 'row', alignItems: 'center', gap: 16, minHeight: 24 }}>
      <Pressable testID={`tree-state-${work.id}`} accessibilityRole="button" accessibilityLabel={`${es.library.changeState}: ${es.library.states[state].name}`} hitSlop={12} onPress={(event) => show({ kind: 'states', id: work.id, at: spot(event) })}>
        <StateName state={state} size={12} color={p.ink2} />
      </Pressable>
      {line ? <Text style={{ flexShrink: 1, fontSize: 12, color: p.ink3 }}>{line}</Text> : null}
      <View style={{ flex: 1 }} />
      <Pressable testID={`tree-more-${work.id}`} accessibilityRole="button" accessibilityLabel={es.library.more} hitSlop={12} onPress={(event) => show({ kind: 'more', id: work.id, at: spot(event) })} style={{ width: 24, alignItems: 'center' }}>
        <Icon name="ellipsis" size={18} color={p.ink2} />
      </Pressable>
    </View>
  );
}

/** «Seguir escribiendo»: the tree in progress, with «Dónde estamos» and the way back in. */
function Featured({ work, actions, open, resume, show }: { work: WorkSummary; actions: LibraryActions; open: (id: string) => void; resume: (work: WorkSummary) => void; show: Show }) {
  const p = usePalette();
  const where = cardState(markdownLine(work.whereWeAre ?? ''));
  return (
    <>
      <Text accessibilityRole="header" style={{ marginTop: 28, marginBottom: 10, fontSize: 13, color: p.ink3 }}>{es.library.continueHeading}</Text>
      <View testID="featured" style={{ paddingVertical: 18, paddingHorizontal: 24, borderRadius: 14, borderWidth: 1, borderColor: p.line, backgroundColor: p.raised, gap: 8 }}>
        <CardHead work={work} show={show} line={treeLine(work, true)} />
        <View style={{ flexDirection: 'row', alignItems: 'center', gap: 16, flexWrap: 'wrap' }}>
          <Pressable testID={`tree-${work.id}`} accessibilityRole="button" accessibilityLabel={[work.title, where].filter(Boolean).join(', ')} onPress={() => open(work.id)} style={{ flex: 1, minWidth: 260, gap: 6 }}>
            <Text style={[prose(true, 28), { fontSize: 28, lineHeight: 36, color: p.ink }]}>{work.title}</Text>
            {where ? <Text style={{ fontSize: 14, lineHeight: 22, color: p.ink2 }}>{where}</Text> : null}
            <Delivery work={work} size={12} />
          </Pressable>
          <Btn small label={resumeLabel(work.followed)} onPress={() => resume(work)} testID="resume-writing" />
        </View>
        <Begun work={work} actions={actions} />
      </View>
    </>
  );
}

/** Whether the trees are still to come: the space is being read, or its first copy is on its way from the Mac. */
function useTreesToCome(): boolean {
  const { reading, failure } = useSpace();
  const { running, firstCopy } = useSync();
  if (failure) return false;
  return reading === null || (reading.works.length === 0 && running && firstCopy);
}

/** The quiet line in place of the trees: the space could not be read, or the phone has no works yet and its Mac is sending them. */
export function useFirstCopyLine(): string | null {
  const { mac } = useHub();
  const { reading, failure } = useSpace();
  const { running, progress, problem } = useSync();
  if (failure) return library.unread;
  return firstCopyLine({ paired: mac !== null, works: reading?.works.length ?? 0, running, progress, problem });
}

export function FirstCopy({ line }: { line: string | null }) {
  const p = usePalette();
  const { progress } = useSync();
  if (!line) return null;
  // How far it has got, only when the Mac has said how much there is.
  const counted = progress?.stage === 'receiving' && progress.total > 0 ? progress : null;
  return (
    <View style={{ alignSelf: counted ? 'stretch' : undefined, gap: 8, marginBottom: 10 }}>
      <Text testID="sync-first-copy" style={{ fontSize: 15, lineHeight: 21, color: p.ink3 }}>
        {line}
      </Text>
      {counted ? <KiProgress value={counted.done} max={counted.total} label={line} /> : null}
    </View>
  );
}

/** A library with no trees says so and invites her to start one by talking; while the first copy runs it stays quiet instead. */
export function EmptyLibrary({ wide }: { wide: boolean }) {
  const p = usePalette();
  return (
    <View testID="library-empty" style={{ alignItems: wide ? 'flex-start' : 'center', paddingVertical: wide ? 12 : 28, paddingHorizontal: 4 }}>
      <Text accessibilityRole="header" style={[prose(), { fontSize: 19, lineHeight: 24, color: p.ink }]}>
        {library.noTrees.title}
      </Text>
      <Text style={{ fontSize: 15, lineHeight: 21, marginTop: 4, color: p.ink3 }}>{library.noTrees.line}</Text>
    </View>
  );
}

const startTree = () => router.push('/nuevo-arbol');
const resumeTree = (id: string) => router.push({ pathname: '/nuevo-arbol', params: { draft: id } });

/** A conversation left half way, on the iPhone: a row that takes it up again, with the desktop's «Descartar». */
function DraftRow({ draft, onDiscard }: { draft: TreeDraft; onDiscard: (id: string) => void }) {
  const p = usePalette();
  return (
    <Row
      icon="sprout"
      title={draft.details.name}
      detail={es.library.draft}
      testID={`tree-draft-${draft.id}`}
      onPress={() => resumeTree(draft.id)}
      trailing={
        <Pressable accessibilityRole="button" accessibilityLabel={es.library.discard} hitSlop={8} onPress={() => onDiscard(draft.id)} testID={`tree-draft-discard-${draft.id}`}>
          <Text style={{ fontSize: 15, color: p.moss }}>{es.library.discard}</Text>
        </Pressable>
      }
    />
  );
}

/** A conversation left half way, on the iPad: the desktop's card, with «Retomar la conversación» and «Descartar». */
function DraftCard({ draft, onDiscard, width }: { draft: TreeDraft; onDiscard: (id: string) => void; width?: number }) {
  const p = usePalette();
  return (
    <Card testID={`tree-draft-${draft.id}`} style={{ width, gap: 4 }}>
      <Text style={[prose(), { fontSize: 19, lineHeight: 24, color: p.ink }]}>{draft.details.name}</Text>
      <Text style={{ fontSize: 13, lineHeight: 21, color: p.ink2 }}>{es.library.draft}</Text>
      <Text style={{ fontSize: 13, lineHeight: 21, color: p.ink3 }}>{draftLine(draft)}</Text>
      <View style={{ flexDirection: 'row', gap: 8, marginTop: 8 }}>
        <KiButton variant="primary" size="sm" onClick={() => resumeTree(draft.id)}>{es.library.resume}</KiButton>
        <KiButton variant="quaternary" size="sm" onClick={() => onDiscard(draft.id)}>{es.library.discard}</KiButton>
      </View>
    </Card>
  );
}

function useScreen() {
  const actions = useLibrary();
  const [open, show] = useState<Open | null>(null);
  const [tab, setTab] = useState<Tab>('trees');
  const [adding, setAdding] = useState(false);
  const { drafts, discard } = useTreeDrafts();
  const line = useFirstCopyLine();
  const toCome = useTreesToCome();
  useLaunchStep('tree-menu', (id) => show({ kind: 'tree', id }));
  useLaunchStep('add-tree', () => setAdding(true));
  return { actions, open, show, tab, setTab, adding, setAdding, drafts, discard, line, toCome };
}

type Screen = ReturnType<typeof useScreen>;

/** What is over the page: the sheets and menus, «Añadir árbol» and the notice with its «Deshacer». */
function Over({ screen, works, open }: { screen: Screen; works: readonly WorkSummary[]; open: (id: string) => void }) {
  return (
    <>
      <NoticeBar notice={screen.actions.notice} onDone={screen.actions.hush} />
      <LibraryOverlay open={screen.open} show={screen.show} works={works} actions={screen.actions} openTree={open} />
      {screen.adding ? <AddTree onClose={() => screen.setAdding(false)} /> : null}
    </>
  );
}

function PhoneTrees({ shelf, screen, open }: { shelf: Shelf; screen: Screen; open: (id: string) => void }) {
  const list = { actions: screen.actions, open, show: screen.show };
  return (
    <>
      {shelf.groups.map((group) => (
        <View key={group.state}>
          <GroupHead state={group.state} />
          <TreeList works={group.works} {...list} />
        </View>
      ))}
      <TreeList works={shelf.trees} {...list} />
      {screen.drafts.length > 0 ? (
        <View style={{ marginTop: 14 }}>
          <Group>
            {screen.drafts.map((draft) => (
              <DraftRow key={draft.id} draft={draft} onDiscard={screen.discard} />
            ))}
          </Group>
        </View>
      ) : null}
    </>
  );
}

function PhoneLibrary() {
  const p = usePalette();
  const screen = useScreen();
  const { works, shelf, ready, open } = useTrees(false, screen.actions.order);
  const empty = ready && works.every((work) => work.missing) && screen.line === null;
  return (
    <PhoneScreen testID="library">
      <NavBar
        back={{ label: tabs.tu, onPress: () => router.navigate('/tu') }}
        actions={
          <>
            <IconButton name="folder-input" label={es.library.importTree} onPress={() => screen.setAdding(true)} testID="bring-tree" />
            <IconButton name="plus" label={library.newTree.name} onPress={startTree} testID="new-tree" />
          </>
        }
      />
      <LargeTitle>{library.title}</LargeTitle>
      <PhoneBody>
        <FirstCopy line={screen.line} />
        <View style={{ flexDirection: 'row', alignItems: 'center', gap: 6, marginBottom: 12 }}>
          <View style={{ flex: 1 }}>
            <Tabs archived={shelf.archived.length} tab={screen.tab} pick={screen.setTab} count={false} />
          </View>
          <Pressable testID="order" accessibilityRole="button" accessibilityLabel={fill(es.library.orderedBy, { order: es.library.orders[screen.actions.order] })} onPress={(event) => screen.show({ kind: 'order', at: spot(event) })} style={{ width: 44, height: 44, alignItems: 'center', justifyContent: 'center' }}>
            <Icon name="arrow-up-down" size={22} color={p.moss} />
          </Pressable>
        </View>
        {screen.tab === 'archived' ? (
          <Archived works={shelf.archived} actions={screen.actions} show={screen.show} />
        ) : (
          <>
            {empty ? <EmptyLibrary wide={false} /> : null}
            {screen.toCome ? <LibraryGaps /> : null}
            <PhoneTrees shelf={shelf} screen={screen} open={open} />
          </>
        )}
      </PhoneBody>
      <Over screen={screen} works={works} open={open} />
    </PhoneScreen>
  );
}

/** The iPad's bar: what is hers in every tree. */
function WideBar() {
  const p = usePalette();
  return (
    <View style={{ minHeight: 50, flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', paddingHorizontal: 16 }}>
      <Text accessibilityRole="header" style={{ paddingLeft: 12, fontSize: 17, fontWeight: '600', color: p.ink }}>
        {library.title}
      </Text>
      <View style={{ flex: 1 }} />
      {(
        [
          ['voice', es.library.voice, () => router.push('/voz')],
          ['guide', es.library.practice, () => router.push({ pathname: '/documento', params: { doc: 'guide' } })],
          ['settings', es.library.settings, () => router.push('/ajustes')],
        ] as const
      ).map(([id, label, go]) => (
        <Pressable key={id} testID={`library-${id}`} accessibilityRole="button" onPress={go} style={{ minHeight: 44, paddingHorizontal: 14, justifyContent: 'center' }}>
          <Text style={{ fontSize: 13, fontWeight: '600', color: p.ink2 }}>{label}</Text>
        </Pressable>
      ))}
    </View>
  );
}

function WideHead({ screen }: { screen: Screen }) {
  const p = usePalette();
  const { reading } = useSpace();
  return (
    <View style={{ flexDirection: 'row', flexWrap: 'wrap', alignItems: 'flex-end', gap: 12, marginTop: 20 }}>
      <View style={{ flex: 1, minWidth: 240 }}>
        {/* The phone's own folder is named for what it is: it is not said twice. */}
        {reading?.author === es.library.eyebrow ? null : <Eyebrow>{es.library.eyebrow}</Eyebrow>}
        <Text accessibilityRole="header" style={[prose(true, 34), { marginTop: 4, fontSize: 34, lineHeight: 42, color: p.ink }]}>
          {reading?.author ?? ''}
        </Text>
      </View>
      <KiButton variant="quaternary" size="sm" start={<KiIcon name="folder-input" />} onClick={() => screen.setAdding(true)} testID="bring-tree">
        {es.library.importTree}
      </KiButton>
      <KiButton variant="secondary" size="sm" onClick={startTree} start={<KiIcon name="plus" />} testID="new-tree">
        {library.newTree.name}
      </KiButton>
    </View>
  );
}

function WideCards({ works, drafts, across, screen, open }: { works: readonly WorkSummary[]; drafts: readonly TreeDraft[]; across: number; screen: Screen; open: (id: string) => void }) {
  const [inner, setInner] = useState(0);
  const width = inner > 0 ? Math.floor((inner - 14 * (across - 1)) / across) : undefined;
  return (
    <View onLayout={(event) => setInner(event.nativeEvent.layout.width)} style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 14 }}>
      {works.map((work) => (
        <TreeCard key={work.id} work={work} actions={screen.actions} open={open} show={screen.show} width={width} />
      ))}
      {drafts.map((draft) => (
        <DraftCard key={draft.id} draft={draft} onDiscard={screen.discard} width={width} />
      ))}
    </View>
  );
}

function WideTrees({ shelf, screen, open }: { shelf: Shelf; screen: Screen; open: (id: string) => void }) {
  const { width } = useWindowDimensions();
  // Three abreast as the landscape board draws them, two on an iPad held upright, where three would wrap every line of a card.
  const across = fullRow(width) ? 3 : 2;
  const cards = { across, screen, open };
  return (
    <>
      {shelf.groups.map((group) => (
        <View key={group.state}>
          <GroupHead state={group.state} />
          <WideCards works={group.works} drafts={[]} {...cards} />
        </View>
      ))}
      <View style={{ marginTop: shelf.groups.length > 0 ? 14 : 0 }}>
        <WideCards works={shelf.trees} drafts={screen.drafts} {...cards} />
      </View>
    </>
  );
}

function WideLibrary() {
  const p = usePalette();
  const screen = useScreen();
  const { works, shelf, ready, open, resume } = useTrees(true, screen.actions.order);
  const empty = ready && works.every((work) => work.missing) && screen.line === null;
  const ordered = fill(es.library.orderedBy, { order: es.library.orders[screen.actions.order].toLocaleLowerCase('es') });
  return (
    <Detail tone="paper" testID="library">
      <WideBar />
      <ScrollView contentContainerStyle={{ padding: 40, paddingTop: 0, alignItems: 'center' }}>
        <View style={{ width: '100%', maxWidth: 1040 }}>
          <WideHead screen={screen} />
          <View style={{ marginTop: 10 }}>
            <FirstCopy line={screen.line} />
          </View>
          {empty ? <EmptyLibrary wide /> : null}
          {screen.toCome ? <LibraryGaps wide /> : null}
          {shelf.featured && screen.tab === 'trees' ? <Featured work={shelf.featured} actions={screen.actions} open={open} resume={resume} show={screen.show} /> : null}
          <View style={{ flexDirection: 'row', alignItems: 'center', marginTop: 30, marginBottom: 12 }}>
            <Tabs archived={shelf.archived.length} tab={screen.tab} pick={screen.setTab} count />
            <View style={{ flex: 1 }} />
            <Pressable testID="order" accessibilityRole="button" onPress={(event) => screen.show({ kind: 'order', at: spot(event) })} style={{ minHeight: 44, flexDirection: 'row', alignItems: 'center', gap: 6 }}>
              <Icon name="arrow-up-down" size={14} color={p.ink2} />
              <Text style={{ fontSize: 13, color: p.ink2 }}>{ordered}</Text>
            </Pressable>
          </View>
          {screen.tab === 'archived' ? (
            <Archived works={shelf.archived} actions={screen.actions} show={screen.show} />
          ) : (
            <WideTrees shelf={shelf} screen={screen} open={open} />
          )}
        </View>
      </ScrollView>
      <Over screen={screen} works={works} open={open} />
    </Detail>
  );
}

export function Library() {
  const { width } = useWindowDimensions();
  return shellFor(width) === 'sidebar' ? <WideLibrary /> : <PhoneLibrary />;
}
