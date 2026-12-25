// A root's page: its card (P6), or, for a relation, the two people and where they are together. The iPhone pushes it with a back
// link; the iPad draws it beside the sidebar, with its bar. «Preguntar sobre esta raíz» (the iPhone's «Más», the iPad's bar) opens the
// chat with the Mac's team over the card, as the desktop's root page opens its chat beside it.
import { es, fill } from '@ui/copy/es';
import { router, useLocalSearchParams } from 'expo-router';
import { useState } from 'react';
import { ActionSheetIOS, Pressable, ScrollView, Text, View, useWindowDimensions } from 'react-native';

import type { BranchNode, RootCatalogue, SearchRange, SearchResult } from '@engine/bindings';

import { useEngine } from '../lib/use-fresh';
import { useReads } from '../lib/use-roots';
import { useSpace } from '../lib/space-context';
import { ai as aiWords, roots as copy } from '../model/copy';
import { rootChatPart } from '../model/entries';
import { PANEL, SIDEBAR, shellFor } from '../model/layout';
import { relationModel, type RelationModel } from '../model/relation';
import { rootCard, type FieldLine, type RootCardModel } from '../model/root-card';
import {
  attempt,
  readCanonSearch,
  readCatalogue,
  readMap,
  readMentions,
  readRelations,
  readRoot,
  readTogether,
  type RootsReads,
} from '../model/roots-reads';
import { useTrip } from '../lib/search-context';
import { Found, FoundSentence, Hits, useMarked } from '../search/found';
import { SearchStrip } from '../search/strip';
import { useTravel } from '../search/use-travel';
import { BarButton, WideBar } from '../shell/bar';
import { NavBar, PhoneBody, PhoneScreen } from '../shell/phone';
import { usePanelPlacement, useSide } from '../shell/side';
import { Detail } from '../shell/wide';
import { usePalette } from '../theme/palette';
import { Group, IconButton, Row, Sec, Foot } from '../ui/kit';
import { Bars, BarTitle, Hero, Ini, Kv, Tags } from '../ui/roots-kit';
import { RootChat } from './RootChat';
import { openRoot } from './Roots';

type Page = { kind: 'card'; model: RootCardModel } | { kind: 'relation'; model: RelationModel } | { kind: 'missing' };

/** What the page shows: the card of a root, or the page of a relation, read from the bridge. */
export function pageOf(reads: RootsReads, work: string, rootId: string, nodes: readonly BranchNode[]): Page {
  const catalogue: RootCatalogue | null = attempt(() => readCatalogue(reads, work));
  const view = attempt(() => readRoot(reads, work, rootId));
  if (!catalogue || !view) return { kind: 'missing' };
  const type = catalogue.types.find((item) => item.id === view.summary.typeId);
  const back = type?.plural ?? copy.other;
  if (type?.relation) {
    const together = attempt(() => readTogether(reads, work, rootId));
    if (!together) return { kind: 'missing' };
    const searches =
      together.members.length === 2
        ? [
            attempt(() => readCanonSearch(reads, work, { speaker: together.members[0]?.name ?? '', addressee: together.members[1]?.name ?? '', words: '', scene: '', document: null })),
            attempt(() => readCanonSearch(reads, work, { speaker: together.members[1]?.name ?? '', addressee: together.members[0]?.name ?? '', words: '', scene: '', document: null })),
          ].flatMap((found) => (found ? [found] : []))
        : [];
    return { kind: 'relation', model: relationModel({ view, together, nodes, canon: searches, back }) };
  }
  const relations = attempt(() => readRelations(reads, work, rootId)) ?? [];
  const scenes = new Map<string, number>();
  for (const relation of relations) {
    const found = attempt(() => readTogether(reads, work, relation.relationId));
    if (found) scenes.set(relation.relationId, found.scenes);
  }
  return {
    kind: 'card',
    model: rootCard({
      view,
      catalogue,
      relations,
      scenes,
      map: attempt(() => readMap(reads, work)),
      mentions: attempt(() => readMentions(reads, work, rootId)),
      nodes,
    }),
  };
}

function usePage(): { page: Page; work: string | null } {
  const { work, root } = useLocalSearchParams<{ work?: string; root?: string }>();
  const reads = useReads();
  const { reading } = useSpace();
  const nodes = work && reading ? (reading.views[work]?.nodes ?? []) : [];
  const page = useEngine<Page>(() => (reads && work && root ? pageOf(reads, work, root, nodes) : { kind: 'missing' }), [reads, work, root]);
  return { page, work: work ?? null };
}

function toneOf(model: { id: string }, catalogue: readonly string[]): number {
  return Math.max(0, [...catalogue].sort().indexOf(model.id));
}

const inRoot = (id: string) => (result: SearchResult): boolean => result.place.area === 'roots' && result.place.rootId === id;

/** The matches that fall in the `length` characters that start at `at`, counted from there. */
function within(matches: readonly SearchRange[], at: number, length: number): SearchRange[] {
  return matches.filter(({ start, end }) => end > at && start < at + length).map(({ start, end }) => ({ start: Math.max(0, start - at), end: Math.min(length, end - at) }));
}

/** Her name, her other names and her fields, as the card draws them, with the words of the search marked. */
function Sheet({ model, work, tones }: { model: RootCardModel; work: string; tones: readonly string[] }) {
  const here = inRoot(model.id);
  const trip = useTrip(here);
  const drawn = [model.name, ...model.tags, ...model.fields.map((line) => line.pieces.map((piece) => piece.text).join(''))];
  return (
    <>
      <Hero initials={model.initials} name={model.name} said={<Found text={model.name} here={here} />} line={model.subtitle} toneAt={toneOf(model, tones)} />
      <Tags items={model.tags} draw={(tag) => <Found text={tag} here={here} />} />
      {trip && !drawn.some((text) => text.includes(trip.text)) ? <FoundSentence result={trip} /> : null}
      <Fields model={model} work={work} />
    </>
  );
}

/** The words of a field: those that name another root open it. */
function FieldText({ line, work, here }: { line: FieldLine; work: string; here: (result: SearchResult) => boolean }) {
  const p = usePalette();
  const marked = useMarked(line.pieces.map((piece) => piece.text).join(''), here);
  const starts = line.pieces.map((_, index) => line.pieces.slice(0, index).reduce((sum, piece) => sum + piece.text.length, 0));
  const words = (index: number, text: string) => <Hits text={text} matches={within(marked, starts[index] ?? 0, text.length)} />;
  return (
    <Text style={{ fontSize: 16, lineHeight: 22, color: p.ink }}>
      {line.pieces.map((piece, index) =>
        piece.rootId ? (
          <Text
            key={index}
            accessibilityRole="link"
            onPress={() => openRoot(work, piece.rootId ?? '')}
            style={{ color: p.ink, textDecorationLine: 'underline', textDecorationStyle: 'dotted', textDecorationColor: p.moss }}
          >
            {words(index, piece.text)}
          </Text>
        ) : (
          <Text key={index}>{words(index, piece.text)}</Text>
        ),
      )}
    </Text>
  );
}

function Fields({ model, work }: { model: RootCardModel; work: string }) {
  if (!model.fields.length) return null;
  return (
    <>
      <Sec>{copy.card.fields}</Sec>
      <Group testID="card-fields">
        {model.fields.map((line, index) => (
          <Kv key={line.label} label={line.label} first={index === 0}>
            <FieldText line={line} work={work} here={inRoot(model.id)} />
          </Kv>
        ))}
      </Group>
    </>
  );
}

function seeOnMap(work: string, rootId: string): void {
  router.push({ pathname: '/mapa', params: { work, centre: rootId } });
}

function Connections({ model, work }: { model: RootCardModel; work: string }) {
  if (!model.connections.length) return null;
  return (
    <>
      <Sec more={copy.card.seeOnMap} onMore={() => seeOnMap(work, model.id)} testID="see-on-map">
        {copy.card.connections}
      </Sec>
      <Group testID="card-connections">
        {model.connections.map((line) => (
          <Row
            key={line.key}
            icon={line.icon ?? undefined}
            title={line.title}
            detail={line.detail ?? undefined}
            meta={line.meta ?? undefined}
            chevron="right"
            onPress={() => openRoot(work, line.rootId)}
            testID={`connection-${line.key}`}
          />
        ))}
      </Group>
    </>
  );
}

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

/** The iPhone's «Más»: the native sheet of actions, with the one this page has. */
function showMore(name: string, part: string | null, onAsk: () => void): void {
  ActionSheetIOS.showActionSheetWithOptions(
    { options: [fill(es.roots.askAbout, { name }), aiWords.entries.cancel], cancelButtonIndex: 1, disabledButtonIndices: part ? [] : [0], message: part ? undefined : aiWords.entries.noPart },
    (index) => (index === 0 ? onAsk() : undefined),
  );
}

function CardPhone({ model, work, tones }: { model: RootCardModel; work: string; tones: readonly string[] }) {
  const asking = useAsking(work);
  const hit = useTrip(inRoot(model.id));
  const toSearch = useTravel().back;
  return (
    <PhoneScreen testID="raiz">
      <NavBar
        back={hit ? { label: es.search.strip.backShort, onPress: toSearch } : { label: model.back, onPress: () => router.back() }}
        actions={<IconButton name="ellipsis" label={copy.more} onPress={() => showMore(model.name, asking.part, () => asking.setOpen(true))} testID="root-more" />}
      />
      <SearchStrip here={inRoot(model.id)} />
      <PhoneBody>
        <Sheet model={model} work={work} tones={tones} />
        <Connections model={model} work={work} />
      </PhoneBody>
      {asking.open && asking.part ? <RootChat work={work} part={asking.part} name={model.name} wide={false} onClose={() => asking.setOpen(false)} launchAsk={asking.launchAsk} /> : null}
    </PhoneScreen>
  );
}

/** The iPad's card: the sheet, and the connections and appearances beside it when there is room, under it when there is not. */
function CardColumns({ model, work, tones, columns }: { model: RootCardModel; work: string; tones: readonly string[]; columns: boolean }) {
  return (
    <ScrollView style={{ flex: 1 }} contentContainerStyle={{ paddingHorizontal: 28, paddingBottom: 24 }}>
      <View style={{ flexDirection: columns ? 'row' : 'column', gap: 24 }}>
        <View style={{ flex: 1, minWidth: 0 }}>
          <Sheet model={model} work={work} tones={tones} />
        </View>
        <View style={{ width: columns ? 340 : undefined, paddingTop: columns ? 40 : 0 }}>
          <Connections model={model} work={work} />
          {model.appearances.length ? (
            <>
              <Sec>{copy.card.appears}</Sec>
              <Bars bars={model.appearances} testID="card-appearances" />
              <Foot>{copy.card.appearsFoot}</Foot>
            </>
          ) : null}
        </View>
      </View>
    </ScrollView>
  );
}

function CardWide({ model, work, tones }: { model: RootCardModel; work: string; tones: readonly string[] }) {
  const { width } = useWindowDimensions();
  const { shown } = useSide();
  const placement = usePanelPlacement();
  const asking = useAsking(work);
  const chat = asking.open && asking.part !== null;
  // Beside the sidebar (and the chat's column, while it is open) the detail may be too narrow for two columns (an iPad held upright):
  // the connections then go under the sheet.
  const columns = width - (shown ? SIDEBAR : 0) - (chat && placement === 'beside' ? PANEL : 0) >= 760;
  return (
    <Detail tone="window" testID="raiz">
      <WideBar crumb={model.back} title={model.name} centre={model.id} panel={chat}>
        <BarButton label={es.roots.askAi} icon="sparkles" disabled={asking.part === null} onPress={() => asking.setOpen(!asking.open)} testID="bar-ask" />
      </WideBar>
      <SearchStrip here={inRoot(model.id)} />
      <View style={{ flex: 1, flexDirection: 'row' }}>
        <CardColumns model={model} work={work} tones={tones} columns={columns} />
        {chat && asking.part ? <RootChat work={work} part={asking.part} name={model.name} wide onClose={() => asking.setOpen(false)} launchAsk={asking.launchAsk} /> : null}
      </View>
    </Detail>
  );
}

function RelationBody({ model, work, tones }: { model: RelationModel; work: string; tones: readonly string[] }) {
  const p = usePalette();
  const [first, second] = model.members ?? [];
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
              <View style={{ paddingVertical: 6, paddingHorizontal: 12, borderRadius: 14, backgroundColor: p.raised, boxShadow: `0 0 0 1px ${p.line}` }}>
                <Text style={{ fontSize: 14, fontWeight: '600', color: p.ink }}>{model.label}</Text>
              </View>
            ) : null}
            {pill(second)}
          </View>
          <Text style={{ textAlign: 'center', marginBottom: 12, fontSize: 13, color: p.ink3 }}>{model.names}</Text>
        </>
      ) : null}
      {model.bars.length ? (
        <>
          <Sec>{copy.relation.together}</Sec>
          <Bars bars={model.bars} testID="relation-bars" />
          {model.tally ? <Foot>{model.tally}</Foot> : null}
        </>
      ) : null}
      {model.latest.length || model.canon ? (
        <>
          <Sec>{copy.relation.latest}</Sec>
          <Group testID="relation-latest">
            {model.latest.map((scene) => (
              <Row key={scene.key} title={scene.title} meta={scene.state} onPress={() => router.push({ pathname: '/escribir', params: { work, part: scene.branchId, title: scene.title } })} testID={`latest-${scene.key}`} />
            ))}
            {model.canon ? <Row icon="tv" title={model.canon} meta={copy.relation.inSeries} testID="relation-canon" /> : null}
          </Group>
        </>
      ) : null}
    </>
  );
}

function RelationPhone({ model, work, tones }: { model: RelationModel; work: string; tones: readonly string[] }) {
  return (
    <PhoneScreen testID="relacion">
      <NavBar
        back={{ label: model.back, onPress: () => router.back() }}
        title={<BarTitle>{model.name}</BarTitle>}
      />
      <PhoneBody>
        <RelationBody model={model} work={work} tones={tones} />
      </PhoneBody>
    </PhoneScreen>
  );
}

function RelationWide({ model, work, tones }: { model: RelationModel; work: string; tones: readonly string[] }) {
  return (
    <Detail tone="window" testID="relacion">
      <WideBar crumb={model.back} title={model.name} />
      <ScrollView contentContainerStyle={{ paddingHorizontal: 28, paddingBottom: 24 }}>
        <View style={{ maxWidth: 720, width: '100%', alignSelf: 'center' }}>
          <RelationBody model={model} work={work} tones={tones} />
        </View>
      </ScrollView>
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

export function RootPage() {
  const { width } = useWindowDimensions();
  const { page, work } = usePage();
  const tones = useTones();
  const wide = shellFor(width) === 'sidebar';
  const p = usePalette();
  if (!work || page.kind === 'missing') {
    return wide ? (
      <Detail tone="window" testID="raiz">
        <WideBar title="" />
        <Text style={{ padding: 28, color: p.ink3 }}>{copy.missing}</Text>
      </Detail>
    ) : (
      <PhoneScreen testID="raiz">
        <NavBar back={{ label: 'Raíces', onPress: () => router.back() }} />
        <Text style={{ padding: 28, color: p.ink3 }}>{copy.missing}</Text>
      </PhoneScreen>
    );
  }
  if (page.kind === 'relation') return wide ? <RelationWide model={page.model} work={work} tones={tones} /> : <RelationPhone model={page.model} work={work} tones={tones} />;
  return wide ? <CardWide model={page.model} work={work} tones={tones} /> : <CardPhone model={page.model} work={work} tones={tones} />;
}

