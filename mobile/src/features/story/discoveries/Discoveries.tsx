// P22 «Descubrimientos» (`iPhoneQuienSabe`, `iPadQuienSabe`): in which part each person finds something out, as moments by when
// they happen or along the work's first level. The rules and the words are the Mac's; everything comes from «Quién lo sabe» of
// each root, and a change here changes that root. A press shows the detail, in a sheet on the iPhone and at the right on the
// iPad, and takes her nowhere.
import { router, useLocalSearchParams } from 'expo-router';
import { useRef, useState, type ComponentRef, type ReactNode } from 'react';
import { ScrollView, Text, View, useWindowDimensions } from 'react-native';
import type { DiscoverySecret } from '@engine/bindings';
import { discoveries as copy } from '@ui/copy/discoveries';
import { es, fill } from '@ui/copy/es';
import { READER, type Glance, type Row, type Whose, nameOf, row as rowOf } from '@ui/rules/story/discoveries';
import { about, lookingAs, ofRow, opening, placedSaid, type Selection } from '@ui/rules/story/discoveries-act';

import { AddDiscovery } from './add';
import { Chips, Toast } from './bits';
import { Moments } from './moments';
import { OldNotes } from './notes';
import { Panel, secretOf } from './panel';
import { Path } from './path';
import { useLaunchStep } from '../../../platform/launch-step';
import { openPart, openRoot } from '../../../space/routes';
import { useSpace } from '../../../space/space-context';
import { useDiscoveries, type DiscoveryController } from './use-discoveries';
import { tabs } from '../../../copy/copy';
import type { DiscoveryPage } from './discoveries-model';
import { shellFor } from '../../../platform/layout';
import { PhoneSheet, SidePanel } from '../../../ui/frame';
import { rootChatPart } from '../../../space/stored-talk';
import { usePanelPlacement } from '../../../ui/side';
import { FoundUnlisted, inKnowledge } from '../../search/found';
import { SearchStrip } from '../../search/strip';
import { WideBar } from '../../../shell/bar';
import { NavBar, PhoneScreen } from '../../../ui/phone';
import { Detail } from '../../../ui/wide';
import { usePalette } from '../../../theme/palette';
import { IconButton } from '../../../ui/kit';
import { Seg } from '../../../ui/page-parts';
import { NewRoot } from '../../roots/NewRoot';
import { RootChat } from '../../roots/RootChat';

type Mode = 'moments' | 'path';


/** What the view is looked at with, and what it has open. */
function useLooking(found: DiscoveryController, wide: boolean) {
  const params = useLocalSearchParams<{ mode?: string; secret?: string; who?: string }>();
  const e2e = process.env.EXPO_PUBLIC_E2E === '1';
  const [picked, setPicked] = useState<Mode | null>(e2e && params.mode ? (params.mode as Mode) : null);
  const [whose, setWhose] = useState<Whose>(null);
  const asked: Selection = e2e && params.secret ? (params.who ? { kind: 'moment', secret: params.secret, who: params.who, fromHistory: false } : { kind: 'history', secret: params.secret }) : null;
  // Nothing chosen yet: the iPad's column opens on the first thing there is; the iPhone waits for a press.
  const [chosen, setChosen] = useState<Selection | undefined>(asked ?? undefined);
  const page = found.page;
  const mode: Mode = picked ?? (page?.route ? 'path' : 'moments');
  const selection = chosen !== undefined ? chosen : wide && page ? opening(page.read, page.route) : null;
  const look = (next: Mode) => {
    setPicked(next);
    found.remember(next === 'path');
    setChosen(lookingAs(page?.read, selection, next === 'path'));
  };
  return { mode, look, whose, setWhose, selection, select: setChosen };
}

type Looking = ReturnType<typeof useLooking>;

/** What her presses do, from a row, a thing to look at or the panel. */
function actionsOf(found: DiscoveryController, looking: Looking, wide: boolean) {
  const read = found.page?.read;
  const said = (who: string) => (read ? nameOf(read, who) : who);
  const save = (change: Parameters<DiscoveryController['save']>[0]) => {
    // The iPhone closes its sheet on a placed moment, so there the sentence is asked for in the notice.
    if (!found.save(change, wide && looking.selection !== null)) return;
    if (change.change.kind === 'add') looking.select({ kind: 'moment', secret: change.secret, who: change.change.who, fromHistory: false });
    // The iPhone's sheet closes once the moment has its place, so that the notice with «Deshacer» is seen.
    else if (!wide && (change.change.kind === 'place' || change.change.kind === 'remove')) looking.select(null);
  };
  const part = (at: number) => {
    const id = read?.parts[at]?.id;
    if (!id) return;
    looking.select(null);
    openPart(found.work, id);
  };
  const glance = (kind: 'answer' | 'choose' | 'yes' | 'go', one: Glance) => {
    if (kind === 'go') return part(one.at);
    if (one.published || kind === 'answer') found.aside(one.key, one.fact);
    if (kind === 'choose') looking.select(about(read, one.secret, one.who, one.key));
    const id = read?.parts[one.at]?.id;
    if (kind === 'yes' && id) {
      const change = { kind: 'reached', who: one.who, know: one.know, part: id, quote: null, property: copy.property } as const;
      save({ secret: one.secret, change, said: placedSaid(one.who, 'knows', said(one.who), one.part) });
    }
  };
  const remove = (row: Row) => {
    const who = row.who[0] ?? READER;
    save({ secret: row.secret, change: { kind: 'remove', who }, said: fill(copy.removed, { name: said(who), secret: row.title }) });
  };
  return { save, part, glance, remove };
}

type Actions = ReturnType<typeof actionsOf>;

/** The row or the thing to look at that the panel is open on. */
function chosenKey(page: DiscoveryPage, selection: Selection): string | null {
  if (!selection || selection.kind === 'add') return null;
  if (selection.glance) return selection.glance;
  const { read } = page;
  const moment = read.moments.find(
    (one) => read.secrets[one.secret]?.id === selection.secret && (selection.kind === 'history' ? !one.pending : one.pending && one.who.includes(selection.who)),
  );
  return moment ? rowOf(read, moment).key : null;
}

/** The sentence, «Momentos | Recorrido» and, on the iPad, «+» on one line under the title. */
function Head({ readerOnly, looking, add }: { readerOnly: boolean; looking: Looking; add: ReactNode }) {
  const p = usePalette();
  const wide = add !== null;
  const options = [{ value: 'moments' as const, label: copy.moments }, { value: 'path' as const, label: copy.path }];
  // With the large sizes of iOS the two halves of a segment cut their words: they are two chips that wrap.
  const large = useWindowDimensions().fontScale > 1.6;
  const seg = large ? (
    <Chips chips={options.map((one) => ({ id: one.value, name: one.label }))} on={looking.mode} onPick={(id) => looking.look(id as Mode)} label={copy.modes} testID="discovery-modes" wrap />
  ) : (
    <Seg options={options} value={looking.mode} onChange={looking.look} label={copy.modes} testID="discovery-modes" />
  );
  return (
    <View testID="discovery-head" style={wide ? { flexDirection: 'row', flexWrap: 'wrap', alignItems: 'flex-start', columnGap: 12, rowGap: 4 } : { gap: 6 }}>
      <Text style={{ flexGrow: 1, flexShrink: 1, flexBasis: wide ? 160 : undefined, fontSize: 14, lineHeight: 20, color: p.ink2 }}>{readerOnly ? copy.subReader : copy.sub}</Text>
      {wide ? <View style={{ width: 220 }}>{seg}</View> : seg}
      {add}
    </View>
  );
}

function Views({ found, looking, actions, wide, add }: { found: DiscoveryController; looking: Looking; actions: Actions; wide: boolean; add: ReactNode }) {
  const p = usePalette();
  const page = found.page;
  if (!page) return <Text style={{ marginTop: 24, textAlign: 'center', fontSize: 15, color: p.ink3 }}>{es.whoKnows.failed}</Text>;
  const { read } = page;
  const chips = read.readerOnly ? [] : [{ id: null, name: copy.everyone }, { id: READER, name: copy.reader }, ...read.people.map((one) => ({ id: one.id, name: nameOf(read, one.id) }))];
  return (
    <View style={{ gap: 6 }}>
      <Head readerOnly={read.readerOnly} looking={looking} add={add} />
      {chips.length ? <Chips chips={chips} on={looking.whose} onPick={looking.setWhose} label={copy.whose} testID="whose" /> : null}
      {!read.secrets.length ? (
        <View testID="discoveries-empty" style={{ marginTop: 40, gap: 6 }}>
          <Text style={{ textAlign: 'center', fontSize: 17, fontWeight: '600', color: p.ink }}>{es.whoKnows.emptyTitle}</Text>
          <Text style={{ textAlign: 'center', fontSize: 15, color: p.ink3 }}>{es.whoKnows.emptyDetail}</Text>
        </View>
      ) : looking.mode === 'moments' ? (
        <Moments
          read={read}
          whose={looking.whose}
          chosen={chosenKey(page, looking.selection)}
          unsaved={found.unsaved && looking.selection ? chosenKey(page, looking.selection) : null}
          onOpen={(row) => looking.select(ofRow(row))}
          onRoot={(id) => openRoot(found.work, id)}
          onRemove={actions.remove}
          onPart={actions.part}
          onGlance={actions.glance}
        />
      ) : (
        <Path
          read={read}
          whose={looking.whose}
          chosen={looking.selection && looking.selection.kind !== 'add' ? looking.selection.secret : null}
          wide={wide}
          onHistory={(secret) => looking.select({ kind: 'history', secret })}
          onMoment={(secret, who) => looking.select({ kind: 'moment', secret, who, fromHistory: true })}
        />
      )}
      <OldNotes notes={page.notes} onRemove={(note) => found.removeNote(note.id, note.revision)} />
    </View>
  );
}

/** The sheet of the iPhone, or the iPad's column, with what is chosen. */
function Chosen({ found, looking, actions, wide, onNewRoot, onAsk }: { found: DiscoveryController; looking: Looking; actions: Actions; wide: boolean; onNewRoot: () => void; onAsk: (secret: DiscoverySecret) => void }) {
  const p = usePalette();
  const { page, notice } = found;
  const selection = looking.selection;
  if (!page || !selection) return null;
  const close = () => looking.select(null);
  const title = selection.kind === 'add' ? copy.addTitle : (secretOf(page.read, selection.secret)?.name ?? '');
  const body: ReactNode = selection.kind === 'add' ? (
    <AddDiscovery page={page} onSave={actions.save} onNewRoot={onNewRoot} onCancel={close} />
  ) : (
    <Panel
      read={page.read}
      selection={selection}
      summaries={page.summaries}
      written={found.written}
      onSave={actions.save}
      onSelect={looking.select}
      onPart={actions.part}
      onWrite={(part) => {
        close();
        openPart(found.work, part);
      }}
      onUnwritten={() => found.setWritten(null)}
      onFine={found.aside}
      onRoot={(id) => {
        close();
        openRoot(found.work, id);
      }}
      onAsk={onAsk}
    />
  );
  // Inside the sheet too: what could not be saved is said where she is.
  const toast = notice && !wide ? <Toast notice={notice} onSecond={() => found.setNotice(null)} /> : null;
  if (!wide) {
    return (
      <PhoneSheet visible onClose={close} top={160} title={title} testID="discovery-sheet">
        {toast}
        {body}
      </PhoneSheet>
    );
  }
  const header = (
    <>
      <Text accessibilityRole="header" numberOfLines={2} style={{ flex: 1, paddingLeft: 4, fontSize: 17, color: p.ink }}>{title}</Text>
      <IconButton name="x" label={copy.close} onPress={close} testID="panel-close" />
    </>
  );
  return (
    <SidePanel header={header} testID="discovery-side">
      {body}
    </SidePanel>
  );
}

export function DiscoveriesScreen() {
  const p = usePalette();
  // A screenshot launch looks further down, as a finger would.
  const list = useRef<ComponentRef<typeof ScrollView>>(null);
  useLaunchStep('scroll', (y) => list.current?.scrollTo({ y: Number(y), animated: false }));
  const { width } = useWindowDimensions();
  const wide = shellFor(width) === 'sidebar';
  const { reading, current } = useSpace();
  const params = useLocalSearchParams<{ work?: string }>();
  const work = params.work ?? current?.id ?? '';
  const found = useDiscoveries(work);
  // Where the column would lie over what she came to see, it waits for a press, as on the iPhone.
  const room = usePanelPlacement() === 'beside' && wide;
  const looking = useLooking(found, room);
  const actions = actionsOf(found, looking, wide);
  const [adding, setAdding] = useState(false);
  const [asking, setAsking] = useState<string | null>(null);
  const part = rootChatPart(reading?.resumes[work]);
  const add = () => {
    found.setNotice(null);
    looking.select({ kind: 'add' });
  };
  const ask = (secret: DiscoverySecret) => {
    looking.select(null);
    setAsking(secret.name);
  };
  const open = !wide || !looking.selection;
  const notice = found.notice && (wide || open) ? (
    <View style={{ position: 'absolute', left: 16, right: 16, bottom: 12, alignItems: 'center' }}>
      <Toast notice={found.notice} onSecond={() => found.setNotice(null)} />
    </View>
  ) : null;
  const over = (
    <>
      {asking && part ? <RootChat work={work} part={part} name={asking} wide={wide} onClose={() => setAsking(null)} /> : null}
      {adding ? (
        <NewRoot
          key={work}
          work={work}
          visible
          onClose={() => setAdding(false)}
          onCreated={(id) => {
            setAdding(false);
            openRoot(work, id);
          }}
        />
      ) : null}
    </>
  );
  const chosen = (
    <Chosen
      found={found}
      looking={looking}
      actions={actions}
      wide={wide}
      onNewRoot={() => {
        looking.select(null);
        setAdding(true);
      }}
      onAsk={ask}
    />
  );
  const addButton = <IconButton name="plus" label={copy.add} onPress={add} testID="discovery-add-button" />;
  useLaunchStep('discovery-add', add, found.page !== null);
  const views = <Views found={found} looking={looking} actions={actions} wide={wide} add={wide ? addButton : null} />;
  if (wide) {
    return (
      <Detail tone="window" testID="quien-sabe">
        <WideBar title={copy.title} iconPlaces />
        <SearchStrip here={inKnowledge} />
        <View style={{ flex: 1, flexDirection: 'row' }}>
          <View style={{ flex: 1 }}>
            <ScrollView contentContainerStyle={{ paddingHorizontal: 28, paddingBottom: 80 }}>
              <FoundUnlisted />
              {views}
            </ScrollView>
            {notice}
          </View>
          {asking ? null : chosen}
          {over}
        </View>
      </Detail>
    );
  }
  return (
    <PhoneScreen testID="quien-sabe">
      <NavBar back={{ label: tabs.ramas, onPress: () => router.back() }} title={<Text accessibilityRole="header" numberOfLines={1} adjustsFontSizeToFit maxFontSizeMultiplier={1.2} style={{ fontSize: 17, fontWeight: '600', color: p.ink }}>{copy.title}</Text>} actions={addButton} />
      <SearchStrip here={inKnowledge} />
      <ScrollView ref={list} contentContainerStyle={{ paddingHorizontal: 16, paddingBottom: 80 }}>
        <FoundUnlisted />
        {views}
      </ScrollView>
      {notice}
      {chosen}
      {over}
    </PhoneScreen>
  );
}
