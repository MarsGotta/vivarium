// P22 Quién sabe qué: what each one knows of each secret at the end of a part. The desktop's table, which the engine derives from
// the secrets; what she says of a cross is written in the secret, and can be taken back.
import { router, useLocalSearchParams } from 'expo-router';
import { useState, type ReactNode } from 'react';
import { Pressable, ScrollView, Text, View, useWindowDimensions } from 'react-native';
import type { AdditionOutcome, KnowsCell, KnowsState, WhoKnows } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';

import { useEngine } from '../lib/use-fresh';
import { useSpace } from '../lib/space-context';
import { knowsCards, type KnowsBy, type KnowsCard, type KnowsRow } from '../model/who-knows';
import { review as shell, roots as copy } from '../model/copy';
import { shellFor } from '../model/layout';
import { PhoneSheet } from '../review/frame';
import { FoundUnlisted, inKnowledge } from '../search/found';
import { SearchStrip } from '../search/strip';
import { WideBar } from '../shell/bar';
import { NavBar, PhoneScreen } from '../shell/phone';
import { Detail } from '../shell/wide';
import { usePalette, withAlpha, type Palette } from '../theme/palette';
import { Icon } from '../ui/Icon';
import { Btn, Foot, Group, IconButton, Row, Sec } from '../ui/kit';
import { AppModal } from '../ui/modal';
import { Seg, Switch } from '../ui/page';
import { BarTitle } from '../ui/roots-kit';
import { openRoot } from './Roots';

const words = es.whoKnows;
type Cross = { secret: string; who: string };

/** `.vv-sabe`: the circle says what one knows: full, half or empty. */
function Mark({ state, p }: { state: KnowsCell['state']; p: Palette }) {
  return (
    <View style={{ width: 12, height: 12, borderRadius: 6, borderWidth: 1.5, borderColor: state === 'unaware' ? p.line2 : p.moss, overflow: 'hidden', flexDirection: 'row' }}>
      <View style={{ flex: 1, backgroundColor: state === 'unaware' ? 'transparent' : p.moss }} />
      <View style={{ flex: 1, backgroundColor: state === 'knows' ? p.moss : 'transparent' }} />
    </View>
  );
}

function Line({ row, onPress }: { row: KnowsRow; onPress: () => void }) {
  const p = usePalette();
  return (
    <Pressable
      testID={row.cross ? `knows-${row.cross.secret}-${row.cross.who}` : 'knows-more'}
      accessibilityRole="button"
      accessibilityLabel={`${row.name}, ${row.says}`}
      onPress={onPress}
      style={{ flexDirection: 'row', alignItems: 'center', gap: 10, minHeight: 45, paddingHorizontal: 16, borderTopWidth: 1, borderTopColor: p.line }}
    >
      <Mark state={row.mark} p={p} />
      <Text style={{ flex: 1, fontSize: 15, color: p.ink }}>{row.name}</Text>
      <Text style={{ fontSize: 14, color: p.ink3 }}>{row.says}</Text>
    </Pressable>
  );
}

function CardOf({ card, by, onCross, onMore }: { card: KnowsCard; by: KnowsBy; onCross: (cross: Cross) => void; onMore: (id: string) => void }) {
  const p = usePalette();
  return (
    <View testID={`knows-card-${card.id}`} style={{ borderRadius: 12, backgroundColor: p.raised, overflow: 'hidden' }}>
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: 10, minHeight: 41, paddingHorizontal: 16 }}>
        <Icon name={by === 'secret' ? 'lock' : 'user'} size={16} color={p.ink2} />
        <Text accessibilityRole="header" style={{ flex: 1, fontSize: 16, fontWeight: '600', color: p.ink }}>{card.title}</Text>
      </View>
      {card.rows.map((row) => (
        <Line key={row.cross ? `${row.cross.secret}-${row.cross.who}` : 'rest'} row={row} onPress={() => (row.cross ? onCross(row.cross) : onMore(card.id))} />
      ))}
    </View>
  );
}

/** The table as the engine derives it up to `through`, and the one change she can make to it. */
function useWhoKnows() {
  const { space, reading, current } = useSpace();
  const params = useLocalSearchParams<{ work?: string }>();
  const work = params.work ?? current?.id ?? '';
  const [through, setThrough] = useState<string | null>(null);
  const [drafts, setDrafts] = useState(true);
  const [changes, setChanges] = useState(0);
  const [notice, setNotice] = useState<{ text: string; id: string | null } | null>(null);
  const table = useEngine<WhoKnows | null>(() => {
    if (!space || !work) return null;
    try {
      return JSON.parse(space.whoKnows(work, through ?? undefined, drafts)) as WhoKnows;
    } catch {
      return null;
    }
  }, [space, work, through, drafts, changes, reading]);

  const say = (cross: Cross, state: KnowsState) => {
    if (!space || !table?.moment) return;
    try {
      const outcome = JSON.parse(space.setKnows(work, cross.secret, cross.who, table.moment, JSON.stringify(state))) as AdditionOutcome | null;
      if (outcome?.kind === 'added') setNotice({ text: fill(words.changed, { name: outcome.name }), id: outcome.id });
      setChanges((count) => count + 1);
    } catch {
      setNotice({ text: words.changeFailed, id: null });
    }
  };
  const undo = () => {
    if (!space || !notice?.id) return;
    try {
      space.undoAddition(work, notice.id);
      setNotice(null);
      setChanges((count) => count + 1);
    } catch {
      setNotice({ text: words.undoFailed, id: null });
    }
  };
  return { work, table, drafts, setDrafts, setThrough, say, undo, notice };
}

type Knows = ReturnType<typeof useWhoKnows>;

/** One cross: what one knows of one secret, since when, and what she can say instead. */
function CrossSheet({ knows, cross, wide, onClose }: { knows: Knows; cross: Cross; wide: boolean; onClose: () => void }) {
  const p = usePalette();
  const secret = knows.table?.secrets.find((one) => one.id === cross.secret);
  const person = knows.table?.people.find((one) => one.id === cross.who);
  const cell = secret?.cells.find((one) => one.who === cross.who);
  if (!secret || !person || !cell) return null;
  const later = cell.later ? fill(cell.later.suspects ? words.laterSuspects : words.laterKnows, { name: person.name, label: cell.later.label }) : null;
  const since = cell.since ? fill(words.since, { state: words[cell.state], since: cell.since }) : words[cell.state];
  const title = fill(words.detail, { name: person.name, secret: secret.name });
  return (
    <Over wide={wide} title={title} onClose={onClose}>
      <View style={{ gap: 8 }}>
        <Text style={{ fontSize: 17, fontWeight: '600', color: p.ink }}>{since}</Text>
        {cell.sentence ? <Text style={{ fontFamily: 'Newsreader', fontSize: 17, color: p.ink2 }}>{cell.sentence}</Text> : null}
        {cell.sinceId ? (
          <Btn
            small
            variant="quiet"
            label={fill(words.goTo, { label: cell.since ?? '' })}
            onPress={() => {
              onClose();
              router.navigate({ pathname: '/escribir', params: { work: knows.work, part: cell.sinceId! } });
            }}
            testID="knows-go"
          />
        ) : null}
        <Sec>{words.now}</Sec>
        <Seg
          options={(['knows', 'suspects', 'unaware'] as const).map((value) => ({ value, label: words[value] }))}
          value={cell.state}
          onChange={(state) => knows.say(cross, state)}
          label={words.now}
          testID="knows-say"
        />
        <Foot>{words.changes}</Foot>
        {later ? (
          <>
            <Sec>{words.later}</Sec>
            <Text style={{ fontSize: 15, color: p.ink2 }}>{later}</Text>
          </>
        ) : null}
        {knows.notice ? <Notice knows={knows} /> : null}
        <Btn
          wide
          variant="secondary"
          label={words.openSecret}
          onPress={() => {
            onClose();
            openRoot(knows.work, secret.id);
          }}
          testID="knows-open"
        />
      </View>
    </Over>
  );
}

/** A sheet on the phone; on the iPad a card over the table, as its other cards. */
function Over({ wide, title, onClose, children }: { wide: boolean; title: string; onClose: () => void; children: ReactNode }) {
  const p = usePalette();
  if (!wide) {
    return (
      <PhoneSheet visible onClose={onClose} top={300} title={title} testID="knows-detail">
        {children}
      </PhoneSheet>
    );
  }
  return (
    <AppModal visible transparent animationType="fade" onRequestClose={onClose}>
      <View style={{ flex: 1, alignItems: 'center', justifyContent: 'center', padding: 24 }}>
        <Pressable accessibilityLabel={shell.close} onPress={onClose} style={{ position: 'absolute', top: 0, left: 0, right: 0, bottom: 0, backgroundColor: withAlpha(p.scrimRgb, 0.12) }} />
        <View testID="knows-detail" accessibilityViewIsModal style={{ width: 380, maxHeight: '85%', borderRadius: 14, backgroundColor: p.window, boxShadow: `0 8px 30px ${withAlpha(p.shadowRgb, 0.22)}` }}>
          <View style={{ flexDirection: 'row', alignItems: 'center', minHeight: 50, paddingHorizontal: 8 }}>
            <Text accessibilityRole="header" style={{ flex: 1, paddingLeft: 8, fontSize: 17, fontWeight: '600', color: p.ink }}>{title}</Text>
            <IconButton name="x" label={shell.close} onPress={onClose} testID="sheet-close" />
          </View>
          <ScrollView contentContainerStyle={{ padding: 16, paddingTop: 0 }}>{children}</ScrollView>
        </View>
      </View>
    </AppModal>
  );
}

function Notice({ knows }: { knows: Knows }) {
  const p = usePalette();
  return (
    <View testID="knows-notice" accessibilityLiveRegion="polite" style={{ flexDirection: 'row', alignItems: 'center', minHeight: 48, paddingHorizontal: 14, borderRadius: 14, backgroundColor: p.ink }}>
      <Text style={{ flex: 1, fontSize: 15, color: p.window }}>{knows.notice?.text}</Text>
      {knows.notice?.id ? (
        <Pressable testID="knows-undo" accessibilityRole="button" accessibilityLabel={words.undo} onPress={knows.undo} style={{ minHeight: 44, justifyContent: 'center', paddingHorizontal: 8 }}>
          <Text style={{ fontSize: 15, fontWeight: '600', color: p.window }}>{words.undo}</Text>
        </Pressable>
      ) : null}
    </View>
  );
}

/** «Al acabar 8 (III)»: the part the table stands at, and the list of them with whether drafts count. */
function Moment({ knows }: { knows: Knows }) {
  const p = usePalette();
  const [open, setOpen] = useState(false);
  const { table } = knows;
  const moment = table?.moments.find((one) => one.id === table.moment);
  if (!table || !moment) return null;
  const title = fill(words.atEnd, { label: '' }).trim();
  return (
    <>
      <Group>
        <Row icon="flag" title={title} meta={moment.label} chevron={open ? 'down' : 'right'} onPress={() => setOpen(!open)} testID="knows-moment" />
        {open ? (
          <View style={{ flexDirection: 'row', alignItems: 'center', minHeight: 48, paddingHorizontal: 16, gap: 12 }}>
            <Text style={{ flex: 1, fontSize: 16, color: p.ink }}>{words.drafts}</Text>
            <Pressable testID="knows-drafts" accessibilityRole="switch" accessibilityLabel={words.draftsLabel} accessibilityState={{ checked: knows.drafts }} onPress={() => knows.setDrafts(!knows.drafts)} style={{ minHeight: 44, justifyContent: 'center' }}>
              <Switch on={knows.drafts} />
            </Pressable>
          </View>
        ) : null}
        {open
          ? [...table.moments].reverse().map((one) => (
              <Row key={one.id} title={fill(words.atEnd, { label: one.label })} current={one.id === table.moment} onPress={() => (knows.setThrough(one.id), setOpen(false))} testID={`knows-at-${one.id}`} />
            ))
          : null}
      </Group>
    </>
  );
}

function Body({ knows, wide, width }: { knows: Knows; wide: boolean; width: number }) {
  const p = usePalette();
  const params = useLocalSearchParams<{ by?: string; who?: string; secret?: string }>();
  const [by, setBy] = useState<KnowsBy>(params.by === 'person' ? 'person' : 'secret');
  const [open, setOpen] = useState<ReadonlySet<string>>(new Set());
  const [cross, setCross] = useState<Cross | null>(params.secret && params.who ? { secret: params.secret, who: params.who } : null);
  const { table } = knows;
  if (!table) return <Text style={{ marginTop: 24, textAlign: 'center', fontSize: 15, color: p.ink3 }}>{words.failed}</Text>;
  if (table.secrets.length === 0) {
    return (
      <View testID="knows-empty" style={{ marginTop: 40, gap: 6 }}>
        <Text style={{ textAlign: 'center', fontSize: 17, fontWeight: '600', color: p.ink }}>{words.emptyTitle}</Text>
        <Text style={{ textAlign: 'center', fontSize: 15, color: p.ink3 }}>{words.emptyDetail}</Text>
      </View>
    );
  }
  // Two columns of cards where the iPad's detail has room for them, each column stacked on its own.
  const columns = wide && width >= 760 ? 2 : 1;
  const cards = knowsCards(table, by, open);
  const top = { maxWidth: columns === 2 ? 400 : undefined };
  return (
    <View testID="knows-body" style={{ gap: 12 }}>
      <View style={top}>
        <Seg options={[{ value: 'secret' as const, label: copy.knows.bySecret }, { value: 'person' as const, label: copy.knows.byPerson }]} value={by} onChange={setBy} label={words.title} testID="knows-by" />
      </View>
      <View style={top}>
        <Moment knows={knows} />
      </View>
      {knows.notice && !cross ? <Notice knows={knows} /> : null}
      <View style={{ flexDirection: 'row', alignItems: 'flex-start', gap: 16 }}>
        {Array.from({ length: columns }, (_, column) => (
          <View key={column} style={{ flex: 1, gap: 12 }}>
            {cards
              .filter((_card, index) => index % columns === column)
              .map((card) => (
                <CardOf key={card.id} card={card} by={by} onCross={setCross} onMore={(id) => setOpen((was) => new Set([...was, id]))} />
              ))}
          </View>
        ))}
      </View>
      {cross ? <CrossSheet knows={knows} cross={cross} wide={wide} onClose={() => setCross(null)} /> : null}
    </View>
  );
}

export function WhoKnowsScreen() {
  const { width } = useWindowDimensions();
  const knows = useWhoKnows();
  if (shellFor(width) === 'sidebar') {
    return (
      <Detail tone="window" testID="quien-sabe">
        <WideBar title={words.title} />
        <SearchStrip here={inKnowledge} />
        <ScrollView contentContainerStyle={{ paddingHorizontal: 28, paddingBottom: 24, gap: 12 }}>
          <FoundUnlisted />
          <Body knows={knows} wide width={width - 320} />
        </ScrollView>
      </Detail>
    );
  }
  return (
    <PhoneScreen testID="quien-sabe">
      <NavBar back={{ label: 'Raíces', onPress: () => router.back() }} title={<BarTitle>{words.title}</BarTitle>} />
      <SearchStrip here={inKnowledge} />
      <ScrollView contentContainerStyle={{ paddingHorizontal: 16, paddingBottom: 24, gap: 12 }}>
        <FoundUnlisted />
        <Body knows={knows} wide={false} width={width} />
      </ScrollView>
    </PhoneScreen>
  );
}
