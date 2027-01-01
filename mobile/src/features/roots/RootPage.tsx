// A root's page: its card (P6), or, for a relation, the two people and where they are together. The iPhone pushes it with a back
// link; the iPad draws it beside the sidebar, with its bar. «Preguntar sobre esta raíz» (the iPhone's «Más», the iPad's bar) opens the
// chat with the Mac's team over the card, as the desktop's root page opens its chat beside it.
import { es, fill } from '@ui/copy/es';
import { joinedBy, sameName } from '@ui/rules/roots/properties';
import { relationSince, type RootRow } from '@ui/rules/roots/root-page';
import { router, useLocalSearchParams } from 'expo-router';
import { useState } from 'react';
import { ActionSheetIOS, Pressable, ScrollView, Text, View, useWindowDimensions } from 'react-native';

import type { BranchNode, RootCatalogue, SearchResult } from '@engine/bindings';

import { openMap, openPart, openRoot, useRequest } from '../../space/routes';
import { useEngine } from '../../space/use-fresh';
import { useReads } from '../../space/use-reads';
import { useSpace } from '../../space/space-context';
import { ai as aiWords, roots as copy, tabs } from '../../copy/copy';
import { rootChatPart } from '../../space/stored-talk';
import { shellFor, twoColumns } from '../../platform/layout';
import { relationModel, type RelationModel } from './relation';
import {
  attempt,
  readCanonSearch,
  readCatalogue,
  readRoot,
  readTogether,
  type RootsReads,
} from '../../space/roots-reads';
import { useLaunchStep } from '../../platform/launch-step';
import { useTrip } from '../search/search-context';
import { SearchStrip } from '../search/strip';
import { useTravel } from '../search/use-travel';
import { BarButton, WideBar } from '../../shell/bar';
import { useSide } from '../../ui/side';
import { NavBar, PhoneBody, PhoneScreen } from '../../ui/phone';
import { Detail } from '../../ui/wide';
import { usePalette } from '../../theme/palette';
import { Group, IconButton, proseItalic, Row, Sec, Foot } from '../../ui/kit';
import { Bars, BarTitle, Ini } from '../../ui/roots-kit';
import { Description, Issue, Properties, Joins, RootBody, RootDetail, RootHeader } from './page/page';
import { type Shown } from './page/shown';
import { isPerRoot, RelationGrid } from './page/relation-grid';
import { Prose } from './page/prose';
import { useRoot, type OpenRoot } from './page/use-root';
import { NameDialog } from '../../ui/name-dialog';
import { UndoToast } from '../../ui/undo-toast';
import { RootChat } from './RootChat';

type Page = { kind: 'card'; back: string } | { kind: 'relation'; model: RelationModel } | { kind: 'missing' };

/** What the page shows: the page of a root, or the page of a relation, read from the bridge. */
export function pageOf(reads: RootsReads, work: string, rootId: string, nodes: readonly BranchNode[]): Page {
  const catalogue: RootCatalogue | null = attempt(() => readCatalogue(reads, work));
  const view = attempt(() => readRoot(reads, work, rootId));
  if (!catalogue || !view) return { kind: 'missing' };
  const type = catalogue.types.find((item) => item.id === view.summary.typeId);
  const back = type?.plural ?? copy.other;
  if (!type?.relation) return { kind: 'card', back };
  const together = attempt(() => readTogether(reads, work, rootId));
  if (!together) return { kind: 'missing' };
  const [first, second] = together.members;
  const said = (speaker: string, addressee: string) => attempt(() => readCanonSearch(reads, work, { speaker, addressee, words: '', scene: '', document: null }));
  const searches = first && second && together.members.length === 2 ? [said(first.name, second.name), said(second.name, first.name)].flatMap((found) => (found ? [found] : [])) : [];
  return { kind: 'relation', model: relationModel({ view, together, nodes, canon: searches, back }) };
}

function usePage(): { page: Page; work: string | null; root: string | null } {
  const { work, root } = useLocalSearchParams<{ work?: string; root?: string }>();
  const reads = useReads();
  const page = useEngine<Page>((reading) => (reads && work && root ? pageOf(reads, work, root, reading?.views[work]?.nodes ?? []) : { kind: 'missing' }), [reads, work, root]);
  return { page, work: work ?? null, root: root ?? null };
}

function toneOf(model: { id: string }, catalogue: readonly string[]): number {
  return Math.max(0, [...catalogue].sort().indexOf(model.id));
}

const inRoot = (id: string) => (result: SearchResult): boolean => result.place.area === 'roots' && result.place.rootId === id;

/** Where a root's question goes: the part it hangs on, and the chat while it is open. */
interface Asking {
  readonly part: string | null;
  readonly open: boolean;
  readonly setOpen: (open: boolean) => void;
  readonly launchAsk?: string;
}

function useAsking(work: string): Asking {
  const { reading } = useSpace();
  const { chat, ask } = useLocalSearchParams<{ chat?: string; ask?: string }>();
  const [open, setOpen] = useState(chat === '1' || ask !== undefined);
  return { part: rootChatPart(reading?.resumes[work]), open, setOpen, launchAsk: ask };
}

/** The property a way here asks to open («Ponerle fecha» in Cronología). */
function useAsked(show: (next: Shown) => void): void {
  const { property = '', asked = property } = useLocalSearchParams<{ property?: string; asked?: string }>();
  useRequest(asked, () => show({ kind: 'property', name: property }));
}

/** The sheets a screenshot launch can open (`e2e/steps.ts`). */
function useSheetSteps(show: (next: Shown) => void, open: OpenRoot): void {
  useLaunchStep('property', (name) => show({ kind: 'property', name }));
  useLaunchStep('add-property', () => show({ kind: 'add' }));
  useLaunchStep('connection', (id) => show({ kind: 'connection', id }));
  useLaunchStep('switch', () => show({ kind: 'switch' }), open.templates.length > 0);
}

/** The root's ⋯: the native sheet of actions, as the board lists them. */
function showMore(open: OpenRoot, part: string | null, on: { rename: () => void; template: () => void; ask: () => void }): void {
  const options = [es.roots.rename, es.templates.switchTitle, es.roots.viewOnMap, fill(es.roots.askAbout, { name: open.name }), aiWords.entries.cancel];
  const map = () => openMap(open.work, open.root);
  ActionSheetIOS.showActionSheetWithOptions(
    { options, cancelButtonIndex: 4, disabledButtonIndices: part ? [] : [3], message: part ? undefined : aiWords.entries.noPart },
    (index) => [on.rename, on.template, map, on.ask][index]?.(),
  );
}

/** «Cambiar el nombre»: the former name is kept, as the desktop says. */
function Rename({ open, close }: { open: OpenRoot; close: () => void }) {
  const save = (name: string) => {
    const reads = open.roots.find((root) => root.id === open.root);
    return open.session.rename(reads?.revision ?? open.state.data.revision, name.trim()) ? null : es.roots.renameFailed;
  };
  return <NameDialog title={fill(es.roots.renameTitle, { name: open.name })} label={es.roots.newName} from={open.name} save={save} close={close} />;
}

/** What the page draws over itself: the rename, and what was just done. */
function Over({ open, renaming, done }: { open: OpenRoot; renaming: boolean; done: () => void }) {
  const toast = open.state.toast;
  return (
    <>
      {renaming ? <Rename open={open} close={done} /> : null}
      {toast ? <UndoToast text={toast.text} undo={toast.undo} dismiss={() => open.session.dismiss()} /> : null}
    </>
  );
}

function CardPhone({ open, back, tones }: { open: OpenRoot; back: string; tones: readonly string[] }) {
  const asking = useAsking(open.work);
  const hit = useTrip(inRoot(open.root));
  const toSearch = useTravel().back;
  const [shown, show] = useState<Shown>(null);
  useAsked(show);
  const [renaming, setRenaming] = useState(false);
  useSheetSteps(show, open);
  const more = () => showMore(open, asking.part, { rename: () => setRenaming(true), template: () => show({ kind: 'switch' }), ask: () => asking.setOpen(true) });
  return (
    <PhoneScreen testID="raiz">
      <NavBar
        back={hit ? { label: es.search.strip.backShort, onPress: toSearch } : { label: back, onPress: () => router.back() }}
        actions={<IconButton name="ellipsis" label={copy.more} onPress={more} testID="root-more" />}
      />
      <SearchStrip here={inRoot(open.root)} />
      <PhoneBody scrolls="scroll-root">
        <RootHeader open={open} show={show} tone={toneOf({ id: open.root }, tones)} />
        <RootBody open={open} show={show} />
      </PhoneBody>
      <RootDetail open={open} shown={shown} show={show} />
      {asking.open && asking.part ? <RootChat work={open.work} part={asking.part} name={open.name} wide={false} onClose={() => asking.setOpen(false)} launchAsk={asking.launchAsk} /> : null}
      <Over open={open} renaming={renaming} done={() => setRenaming(false)} />
    </PhoneScreen>
  );
}

/** The iPad's page: the root, what it opens beside it, or its chat. */
function CardWide({ open, back, tones }: { open: OpenRoot; back: string; tones: readonly string[] }) {
  const asking = useAsking(open.work);
  const [shown, show] = useState<Shown>(null);
  useAsked(show);
  const [renaming, setRenaming] = useState(false);
  useSheetSteps(show, open);
  const chat = asking.open && asking.part !== null;
  const { width } = useWindowDimensions();
  // With a detail or the chat open, the column at the right gives its place to it.
  const two = twoColumns(width, useSide().shown) && !chat && (shown === null || shown.kind === 'switch');
  const more = () => showMore(open, asking.part, { rename: () => setRenaming(true), template: () => show({ kind: 'switch' }), ask: () => asking.setOpen(true) });
  return (
    <Detail tone="window" testID="raiz">
      <WideBar crumb={back} title={open.name} centre={open.root} panel={chat || shown !== null}>
        <BarButton label={copy.more} icon="ellipsis" onPress={more} testID="root-more" />
      </WideBar>
      <SearchStrip here={inRoot(open.root)} />
      <View style={{ flex: 1, flexDirection: 'row' }}>
        <ScrollView style={{ flex: 1 }} keyboardShouldPersistTaps="handled" contentContainerStyle={{ paddingHorizontal: 28, paddingBottom: 24 }}>
          <View testID={two ? 'root-columns' : undefined} style={{ maxWidth: two ? 1040 : 720, width: '100%', alignSelf: 'center', flexDirection: two ? 'row' : 'column', alignItems: two ? 'flex-start' : 'stretch', gap: two ? 24 : 0 }}>
            <View style={two ? { flex: 1 } : null}>
              <RootHeader open={open} show={show} tone={toneOf({ id: open.root }, tones)} />
              <RootBody open={open} show={show} joined={!two} />
            </View>
            {two ? <View testID="root-side" style={{ width: 300 }}><Joins open={open} show={show} /></View> : null}
          </View>
        </ScrollView>
        <RootDetail open={open} shown={shown} show={show} />
        {chat && asking.part ? <RootChat work={open.work} part={asking.part} name={open.name} wide onClose={() => asking.setOpen(false)} launchAsk={asking.launchAsk} /> : null}
      </View>
      <Over open={open} renaming={renaming} done={() => setRenaming(false)} />
    </Detail>
  );
}

/** The two people and the words between them, then the relation's own page, and the story they share. */
function RelationBody({ model, open, tones, show }: { model: RelationModel; open: OpenRoot; tones: readonly string[]; show: (next: Shown) => void }) {
  const work = open.work;
  const p = usePalette();
  const [first, second] = model.members ?? [];
  const since = relationSince(open.root, open.state.data.label, open.nodes);
  // Who it joins is at the head, so the property that says it is no row of the card, as on the Mac.
  const joined = joinedBy(open.state.data.properties)?.name ?? '';
  const atHead = (row: RootRow) => isPerRoot(row) || sameName(row.property.name, joined);
  const pill = (member: { id: string; initials: string; name: string }) => (
    <Pressable
      key={member.id}
      testID={`member-${member.id}`}
      accessibilityRole="button"
      accessibilityLabel={member.name}
      onPress={() => openRoot(work, member.id)}
      style={{ minWidth: 44, minHeight: 44, alignItems: 'center', justifyContent: 'center' }}
    >
      <Ini text={member.initials} size={44} toneAt={toneOf(member, tones)} />
    </Pressable>
  );
  return (
    <>
      {first && second ? (
        <>
          <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'center', gap: 14, marginTop: 6, marginBottom: 4 }}>
            {pill(first)}
            {model.label ? (
              <View style={{ flexShrink: 1, paddingVertical: 6, paddingHorizontal: 12, borderRadius: 14, backgroundColor: p.raised, boxShadow: `0 0 0 1px ${p.line}` }}>
                <Text testID="relation-label" style={[proseItalic(false), { fontSize: 14, lineHeight: 20, color: p.mossInk }]}>{model.label}</Text>
              </View>
            ) : null}
            {pill(second)}
          </View>
          {since ? <Text testID="relation-since" style={{ textAlign: 'center', marginBottom: 12, fontSize: 13, color: p.ink3 }}>{since}</Text> : null}
        </>
      ) : null}
      <Description open={open} />
      <Issue open={open} />
      <RelationGrid open={open} names={model.members?.map((member) => member.name) ?? []} show={show} />
      <Properties open={open} show={show} without={model.members ? atHead : undefined} />
      {model.bars.length ? (
        <>
          <Sec>{es.together.strip}</Sec>
          <Bars bars={model.bars} testID="relation-bars" />
          {model.tally ? <Foot>{model.tally}</Foot> : null}
        </>
      ) : null}
      {model.latest.length || model.canon ? (
        <>
          <Sec>{es.together.latest}</Sec>
          <Group testID="relation-latest">
            {model.latest.map((scene) => (
              <Row key={scene.key} title={scene.title} meta={scene.state} onPress={() => openPart(work, scene.branchId, scene.title)} testID={`latest-${scene.key}`} />
            ))}
            {model.canon ? <Row icon="tv" title={model.canon} meta={copy.relation.inSeries} testID="relation-canon" /> : null}
          </Group>
        </>
      ) : null}
    </>
  );
}

function RelationPhone({ model, open, tones }: { model: RelationModel; open: OpenRoot; tones: readonly string[] }) {
  const [shown, show] = useState<Shown>(null);
  return (
    <PhoneScreen testID="relacion">
      <NavBar
        back={{ label: model.back, onPress: () => router.back() }}
        title={<BarTitle>{model.name}</BarTitle>}
      />
      <PhoneBody>
        <RelationBody model={model} open={open} tones={tones} show={show} />
        <Prose open={open} />
      </PhoneBody>
      <RootDetail open={open} shown={shown} show={show} />
      <Over open={open} renaming={false} done={() => undefined} />
    </PhoneScreen>
  );
}

function RelationWide({ model, open, tones }: { model: RelationModel; open: OpenRoot; tones: readonly string[] }) {
  const [shown, show] = useState<Shown>(null);
  return (
    <Detail tone="window" testID="relacion">
      <WideBar crumb={model.back} title={model.name} />
      <View style={{ flex: 1, flexDirection: 'row' }}>
        <ScrollView style={{ flex: 1 }} contentContainerStyle={{ paddingHorizontal: 28, paddingBottom: 24 }}>
          <View style={{ maxWidth: 720, width: '100%', alignSelf: 'center' }}>
            <RelationBody model={model} open={open} tones={tones} show={show} />
            <Prose open={open} />
          </View>
        </ScrollView>
        <RootDetail open={open} shown={shown} show={show} />
      </View>
      <Over open={open} renaming={false} done={() => undefined} />
    </Detail>
  );
}

/** The people of the work in the order that gives each one its tone for good. */
function useTones(): readonly string[] {
  const reads = useReads();
  const { current } = useSpace();
  return useEngine(() => {
    const catalogue = reads && current ? attempt(() => readCatalogue(reads, current.id)) : null;
    const people = new Set(catalogue?.types.filter((type) => type.relationMember).map((type) => type.id));
    return (catalogue?.roots ?? []).filter((root) => people.has(root.typeId)).map((root) => root.id);
  }, [reads, current]);
}

function Missing({ wide }: { wide: boolean }) {
  const p = usePalette();
  const said = <Text style={{ padding: 28, color: p.ink3 }}>{copy.missing}</Text>;
  return wide ? (
    <Detail tone="window" testID="raiz">
      <WideBar title="" />
      {said}
    </Detail>
  ) : (
    <PhoneScreen testID="raiz">
      <NavBar back={{ label: tabs.raices, onPress: () => router.back() }} />
      {said}
    </PhoneScreen>
  );
}

function OpenPage({ page, work, root }: { page: Exclude<Page, { kind: 'missing' }>; work: string; root: string }) {
  const { width } = useWindowDimensions();
  const open = useRoot(work, root);
  const tones = useTones();
  const wide = shellFor(width) === 'sidebar';
  if (!open) return <Missing wide={wide} />;
  if (page.kind === 'relation') return wide ? <RelationWide model={page.model} open={open} tones={tones} /> : <RelationPhone model={page.model} open={open} tones={tones} />;
  return wide ? <CardWide open={open} back={page.back} tones={tones} /> : <CardPhone open={open} back={page.back} tones={tones} />;
}

export function RootPage() {
  const { width } = useWindowDimensions();
  const { page, work, root } = usePage();
  if (!work || !root || page.kind === 'missing') return <Missing wide={shellFor(width) === 'sidebar'} />;
  return <OpenPage key={`${work}/${root}`} page={page} work={work} root={root} />;
}
