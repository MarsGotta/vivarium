// The view of the material (P18), under «Vistas»: what she consults to write, under its kinds and with the canon's transcripts
// apart. The iPhone turns the page to read a thing; the iPad reads it beside the list. A transcript of the canon keeps its own
// reader, where its lines are attributed.
import type { CanonDocument, CanonDocumentView, CanonLineView, MaterialUse } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';
import { isMaterial, pathOfDocument, staysWords, usedWords } from '@ui/rules/material/material';
import { router, useLocalSearchParams } from 'expo-router';
import { type ReactNode, useCallback, useEffect, useState } from 'react';
import { Clipboard, Pressable, Text, View, useWindowDimensions } from 'react-native';

import { type Kept, keptRecordings } from './recordings';
import { useLaunchStep } from '../../platform/launch-step';
import { useSpace } from '../../space/space-context';
import { leaveQuote, useOpenPart } from '../../space/quote';
import { openPart, openRoot } from '../../space/routes';
import { useEngine } from '../../space/use-fresh';
import { useCatalogue } from '../roots/use-roots';
import { useReads } from '../../space/use-reads';
import { tabs } from '../../copy/copy';
import { shellFor, twoColumns } from '../../platform/layout';
import { listFoot, materialList, quoteOf } from './material-model';
import { materialRows } from '../../copy/record-copy';
import { attempt, readCanonDocument, readCanonDocuments } from '../../space/roots-reads';
import { Addition, AdditionLine } from '../roots/addition';
import { useAddition } from '../roots/use-addition';
import type { ReviewPorts } from '../../editor/part-ports';
import { useSide } from '../../ui/side';
import { usePalette } from '../../theme/palette';
import { ActionMenu } from '../../ui/action-menu';
import { useOpenSearch } from '../search/magnifier';
import { Btn, Foot, Group, Row, Sec } from '../../ui/kit';
import { type PageAction } from '../../shell/page';
import { SearchedPage } from '../search/searched-page';
import { Dialog, Sheet, SheetHead, type Spot } from '../../ui/sheet';
import { Icon } from '../../ui/Icon';
import { CanonScreen } from './Canon';
import { MaterialAdd } from './material-add';
import { KeptRecording } from './material-record';
import { Reader, UsedIn } from './material-reader';
import { useWorkViews } from '../../space/use-work-views';

const words = es.material;
const NOTHING: ReviewPorts['saver'] = { current: null };

interface Pressed {
  readonly line: CanonLineView;
  readonly at: Spot;
}

/** «Citar en …», «Añadir a una raíz» and «Copiar» over the line she pressed. */
function useLineActions(work: string, view: CanonDocumentView | null) {
  const { space } = useSpace();
  const part = useOpenPart();
  const [pressed, setPressed] = useState<Pressed | null>(null);
  const ports: ReviewPorts = { space, work, part: view ? pathOfDocument(view.document.id) : '', editor: { current: null }, saver: NOTHING, reread: () => undefined };
  const addition = useAddition(ports, (rootId) => openRoot(work, rootId), () => undefined, () => undefined);
  const cite = (line: CanonLineView) => {
    if (!view || !part) return;
    leaveQuote(part.id, quoteOf(view, line, part.id));
    openPart(work, part.id, part.label);
  };
  const actions = pressed && view
    ? [
        ...(part && part.work === work ? [{ label: fill(words.cite, { part: part.name }), icon: 'quote', onPress: () => cite(pressed.line), testID: 'line-cite' }] : []),
        { label: words.addToRoot, icon: 'trees', onPress: () => void addition.open(pressed.line.text, null, view.document.title), testID: 'line-add' },
        { label: words.copy, icon: 'copy', onPress: () => Clipboard.setString(pressed.line.text), testID: 'line-copy' },
      ]
    : [];
  return { pressed, press: (line: CanonLineView, at: Spot) => setPressed({ line, at }), close: () => setPressed(null), actions, addition };
}

/** «Rosa · 03:21»: who says the line she chose and when; a line of a text says the text's name. */
function lineName(line: CanonLineView, title: string): string {
  return [line.speaker, line.time].filter(Boolean).join(' · ') || title;
}

function LineActions({ lines, onDone }: { lines: ReturnType<typeof useLineActions>; onDone?: () => void }) {
  return (
    <Group testID="line-menu">
      {lines.actions.map((action) => (
        <Row key={action.testID} icon={action.icon} title={action.label} onPress={() => (onDone?.(), action.onPress())} testID={action.testID} />
      ))}
    </Group>
  );
}

/** «Quitar»: asked first when something uses it, and undone from the notice that stays. */
function useRemoval(work: string, open: CanonDocument | null, uses: readonly MaterialUse[], gone: () => void) {
  const { space } = useSpace();
  const [asking, setAsking] = useState(false);
  const [removed, setRemoved] = useState<{ id: string; title: string } | null>(null);
  const [failed, setFailed] = useState(false);
  const run = (change: () => void) => {
    setFailed(false);
    try {
      change();
      return true;
    } catch {
      setFailed(true);
      return false;
    }
  };
  const remove = () => {
    setAsking(false);
    if (!space || !open) return;
    if (run(() => space.removeMaterial(work, open.id))) {
      setRemoved({ id: open.id, title: open.title });
      gone();
    }
  };
  const undo = () => {
    if (removed && run(() => space?.restoreMaterial(work, removed.id))) setRemoved(null);
  };
  return { asking, removed, failed, ask: () => (uses.length ? setAsking(true) : remove()), stay: () => setAsking(false), remove, undo };
}

function RemovalDialog({ removal, title, uses }: { removal: ReturnType<typeof useRemoval>; title: string; uses: readonly MaterialUse[] }) {
  const p = usePalette();
  if (!removal.asking) return null;
  return (
    <Dialog onClose={removal.stay} testID="material-remove-dialog">
      <Text accessibilityRole="header" style={{ fontSize: 17, fontWeight: '600', color: p.ink }}>{fill(words.removeTitle, { title })}</Text>
      <Text style={{ marginTop: 6, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{staysWords(uses, title)}</Text>
      <View style={{ flexDirection: 'row', justifyContent: 'flex-end', gap: 8, marginTop: 14 }}>
        <Btn small variant="quiet" label={words.cancel} onPress={removal.stay} testID="material-remove-cancel" />
        <Btn small variant="danger" label={words.remove} onPress={removal.remove} testID="material-remove-confirm" />
      </View>
    </Dialog>
  );
}

/** «Todavía sin material», as MovilLibre draws it. */
function Empty({ onAdd }: { onAdd: () => void }) {
  const p = usePalette();
  return (
    <View testID="material-empty" style={{ alignItems: 'center', paddingVertical: 32, gap: 8 }}>
      <Icon name="library" size={32} color={p.ink3} />
      <Text accessibilityRole="header" style={{ fontSize: 19, lineHeight: 25, fontFamily: 'Newsreader', textAlign: 'center', color: p.ink }}>{es.canon.emptyTitle}</Text>
      <Text style={{ fontSize: 15, lineHeight: 21, textAlign: 'center', maxWidth: 420, color: p.ink3 }}>{words.emptyDetail}</Text>
      <Btn label={words.add} onPress={onAdd} testID="material-empty-add" style={{ marginTop: 8 }} />
    </View>
  );
}

/** What of each thing the work holds, «1 cita y 1 dato», as the engine counts it. */
function useUsed(work: string, documents: readonly CanonDocument[]): (id: string) => string {
  const { space } = useSpace();
  const used = useEngine(() => {
    const said = new Map<string, string>();
    for (const { id } of documents.filter((item) => isMaterial(item.id))) {
      const uses = (space && attempt(() => JSON.parse(space.materialUsage(work, id)) as MaterialUse[])) || [];
      said.set(id, usedWords(uses.reduce((sum, use) => sum + use.quotes, 0), uses.reduce((sum, use) => sum + use.facts, 0)));
    }
    return said;
  }, [space, work, documents]);
  return (id) => used.get(id) ?? '';
}

function List({ work, documents, viewName, chosen, onPick, onAdd }: { work: string; documents: readonly CanonDocument[]; viewName: string; chosen: string | null; onPick: (id: string) => void; onAdd: () => void }) {
  const used = useUsed(work, documents);
  if (documents.length === 0) return <Empty onAdd={onAdd} />;
  return (
    <View testID="material-list">
      {materialList(documents, viewName, used).map((group) => (
        <View key={group.label}>
          <Sec>{group.label}</Sec>
          <Group>
            {group.rows.map((row) => (
              <Row key={row.id} icon={row.icon} title={row.title} detail={row.detail || undefined} meta={row.meta || undefined} chevron="right" current={row.id === chosen} onPress={() => onPick(row.id)} testID={`thing-${row.id}`} />
            ))}
          </Group>
        </View>
      ))}
      <Foot>{listFoot(viewName)}</Foot>
    </View>
  );
}

function RemovedNotice({ removal }: { removal: ReturnType<typeof useRemoval> }) {
  const p = usePalette();
  return (
    <>
      {removal.removed ? (
        <View testID="material-removed" style={{ flexDirection: 'row', alignItems: 'center', gap: 8, paddingVertical: 8 }}>
          <Text accessibilityLiveRegion="polite" style={{ flex: 1, fontSize: 15, color: p.ink2 }}>{fill(words.removed, { title: removal.removed.title })}</Text>
          <Btn small variant="quiet" label={words.undo} onPress={removal.undo} testID="material-undo" />
        </View>
      ) : null}
      {removal.failed ? <Text accessibilityRole="alert" style={{ fontSize: 13, color: p.ink2 }}>{words.removeFailed}</Text> : null}
    </>
  );
}

/** The documents of the work, the one she reads and where it is used. */
function useMaterial() {
  const reads = useReads();
  const { space, current } = useSpace();
  const { work, doc, line, asked } = useLocalSearchParams<{ work?: string; doc?: string; line?: string; asked?: string }>();
  const id = work ?? current?.id ?? '';
  const documents = useEngine(() => (reads && id ? (attempt(() => readCanonDocuments(reads, id)) ?? []) : []), [reads, id]);
  const [chosen, choose] = useState<string | null>(doc ?? null);
  useEffect(() => choose(doc ?? null), [doc, id, asked]);
  const open = documents.find((item) => item.id === chosen) ?? null;
  const thing = open && isMaterial(open.id) ? open : null;
  const thingId = thing?.id;
  const view = useEngine(() => (reads && thingId !== undefined ? attempt(() => readCanonDocument(reads, id, thingId)) : null), [reads, id, thingId]);
  const uses = useEngine(() => (space && thingId !== undefined ? (attempt(() => JSON.parse(space.materialUsage(id, thingId)) as MaterialUse[]) ?? []) : []), [space, id, thingId]);
  // The line a result of the search took her to, in the thing it named.
  const found = line && thing?.id === doc ? line : null;
  return { id, documents, open, thing, view, uses, choose, found };
}

/** The recordings of this work left unsaved, offered until they are kept or discarded; `open` asks again after adding. */
function useKept(work: string, open: boolean) {
  const [kept, setKept] = useState<readonly Kept[]>([]);
  const read = useCallback(() => setKept(work ? (attempt(() => keptRecordings(work)) ?? []) : []), [work]);
  useEffect(() => {
    if (!open) read();
  }, [open, read]);
  return { kept, read };
}

/** What lies over the page: adding, the actions of a line and what they open, and the question before removing. */
function Over({ adding, onAdded, lines, removal, thing, uses, menu }: { adding: boolean | Kept; onAdded: () => void; lines: ReturnType<typeof useLineActions>; removal: ReturnType<typeof useRemoval>; thing: CanonDocument | null; uses: readonly MaterialUse[]; menu: { at: Spot | null; close: () => void } }) {
  const { width } = useWindowDimensions();
  const { catalogue } = useCatalogue();
  return (
    <>
      {adding ? <MaterialAdd onClose={onAdded} before={adding === true ? null : adding} /> : null}
      {lines.pressed && shellFor(width) === 'tabs' ? (
        <Sheet window onClose={lines.close} testID="line-sheet">
          <SheetHead title={lineName(lines.pressed.line, thing?.title ?? '')} onClose={lines.close} testID="line-sheet" />
          <LineActions lines={lines} onDone={lines.close} />
        </Sheet>
      ) : null}
      {menu.at ? <ActionMenu at={menu.at} actions={[{ label: words.remove, icon: 'trash-2', danger: true, onPress: removal.ask, testID: 'material-remove' }]} onClose={menu.close} testID="material-menu" /> : null}
      <Addition ctl={lines.addition} catalogue={catalogue} wide={shellFor(width) === 'sidebar'} gender="feminine" />
      <AdditionLine ctl={lines.addition} selected={false} onAdd={() => undefined} />
      <RemovalDialog removal={removal} title={thing?.title ?? ''} uses={uses} />
    </>
  );
}

/** The list beside what she reads on the iPad; one or the other on the iPhone, and where the iPad held upright has no room for both. */
function Body({ columns, beside, list, reading, used, back }: { columns: boolean; beside: boolean; list: ReactNode; reading: ReactNode; used: ReactNode; back: ReactNode }) {
  if (!columns) return reading ? [back, reading, used] : list;
  return (
    <View style={{ flexDirection: 'row', gap: 24 }}>
      <View style={{ width: 260 }}>{list}</View>
      <View style={{ flex: 1, minWidth: 0 }}>
        {reading}
        {beside ? null : used}
      </View>
    </View>
  );
}

/** What she reads and where it is used, when a thing is chosen. */
function panes(work: string, thing: CanonDocument | null, view: CanonDocumentView | null, uses: readonly MaterialUse[], lines: ReturnType<typeof useLineActions>, wide: boolean, found: string | null) {
  if (!thing) return { reading: null, used: null };
  const chosen = lines.pressed?.line.id ?? found;
  return {
    reading: view ? (
      <View key="reading">
        <Reader work={work} view={view} titled={wide} chosen={chosen} found={found} onLine={lines.press} />
        {wide && lines.pressed ? <View style={{ marginTop: 10 }}><LineActions lines={lines} /></View> : null}
      </View>
    ) : null,
    used: <UsedIn key="used" work={work} uses={uses} />,
  };
}

/** The bar: the search when there is something to search, «+» over the list and «⋯» over a thing; the iPad has both, and its search is among its places. */
function useBar(viewName: string, has: boolean, thing: CanonDocument | null, wide: boolean, onAdd: () => void) {
  const search = useOpenSearch();
  const [at, setAt] = useState<Spot | null>(null);
  const { width } = useWindowDimensions();
  const reading = thing !== null;
  const actions: PageAction[] = [
    ...(has && !wide ? [{ label: es.search.heading, icon: 'search', onPress: () => search({ label: viewName, pathname: '/canon' }), testID: 'material-search' }] : []),
    ...(wide || !reading ? [{ label: words.add, icon: 'plus', onPress: onAdd, testID: 'material-add-button' }] : []),
    ...(reading ? [{ label: materialRows.more, icon: 'ellipsis', onPress: () => setAt({ x: width - 16, y: 96 }), testID: 'material-more' }] : []),
  ];
  return { actions, menu: { at, close: () => setAt(null) } };
}

/** From a thing on the iPhone, back to the list; from the list, back to Ramas. */
function wayBack(inThing: boolean, viewName: string, toList: () => void) {
  return inThing ? { label: viewName, onPress: toList } : { label: tabs.ramas, onPress: () => router.back() };
}

/** The way back to the list over what she reads, where the iPad's bar has none. */
function ToList({ label, onPress }: { label: string; onPress: () => void }) {
  const p = usePalette();
  return (
    <Pressable accessibilityRole="button" accessibilityLabel={label} onPress={onPress} testID="material-to-list" style={{ minHeight: 44, flexDirection: 'row', alignItems: 'center', alignSelf: 'flex-start', marginLeft: -6 }}>
      <Icon name="chevron-left" size={20} color={p.moss} />
      <Text numberOfLines={1} style={{ fontSize: 15, color: p.moss }}>{label}</Text>
    </Pressable>
  );
}

export function MaterialScreen() {
  const { width } = useWindowDimensions();
  const wide = shellFor(width) === 'sidebar';
  const viewName = useWorkViews().views?.materialName || words.viewName;
  const { id, documents, open, thing, view, uses, choose, found } = useMaterial();
  const [adding, setAdding] = useState<boolean | Kept>(false);
  const { kept, read } = useKept(id, adding !== false);
  useLaunchStep('add', () => setAdding(true));
  const lines = useLineActions(id, view);
  const removal = useRemoval(id, thing, uses, () => choose(null));
  const bar = useBar(viewName, documents.length > 0, thing, wide, () => setAdding(true));
  // Beside the list the column of «Dónde la usas» needs an iPad lying down; upright it goes under the text.
  const beside = wide && width >= 1100;
  const columns = twoColumns(width, useSide().shown) && wide;
  if (open && !thing) return <CanonScreen key={open.id} only={open.id} onBack={() => choose(null)} />;
  const { reading, used } = panes(id, thing, view, uses, lines, wide, found);
  return (
    <SearchedPage
      testID="material"
      title={!wide && thing ? thing.title : viewName}
      back={wayBack(!wide && thing !== null, viewName, () => choose(null))}
      actions={bar.actions}
      searched={(result) => result.place.area === 'material' && result.place.documentId === thing?.id}
      max={wide ? 1180 : 700}
      panel={beside && used ? <View style={{ width: 300, padding: 16 }}>{used}</View> : null}
      over={<Over adding={adding} onAdded={() => setAdding(false)} lines={lines} removal={removal} thing={thing} uses={uses} menu={bar.menu} />}
    >
      <RemovedNotice removal={removal} />
      {kept.map((one) => <KeptRecording key={one.sound} kept={one} onKeep={() => setAdding(one)} onGone={read} />)}
      <Body columns={columns} beside={beside} back={wide ? <ToList key="back" label={viewName} onPress={() => choose(null)} /> : null} list={<List work={id} documents={documents} viewName={viewName} chosen={thing?.id ?? null} onPick={choose} onAdd={() => setAdding(true)} />} reading={reading} used={used} />
    </SearchedPage>
  );
}

/** A work with only transcripts keeps the canon's page; with material of its own, or nothing yet, the material's. */
export function MaterialView() {
  const reads = useReads();
  const { current } = useSpace();
  const { work, doc } = useLocalSearchParams<{ work?: string; doc?: string }>();
  const id = work ?? current?.id ?? '';
  const documents = useEngine(() => (reads && id ? (attempt(() => readCanonDocuments(reads, id)) ?? []) : []), [reads, id]);
  const onlyCanon = documents.length > 0 && !documents.some((item) => isMaterial(item.id)) && !(doc && isMaterial(doc));
  return onlyCanon ? <CanonScreen /> : <MaterialScreen />;
}
