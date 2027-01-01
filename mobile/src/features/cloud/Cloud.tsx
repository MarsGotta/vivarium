// «Copia en la nube» (P25, MovilCopia): how the copy is, its way out, her devices and the last changes, with the detail of one in a
// sheet on the iPhone and at the right on the iPad. With no copy the list is still there, with what was done on this device.
import type { CloudChangeDetail, CloudDay, CloudDeletedTree } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';
import { asRead, changeGroups, changeWhen, changeWords, type ChangeRow, deviceIcon, joinedFrom, leftOutWords, removedWhy, whenWords } from '@ui/rules/cloud/cloud';
import { clockOf } from '@ui/rules/time';
import { router } from 'expo-router';
import { Fragment, type ReactNode, useCallback, useEffect, useMemo, useState } from 'react';
import { type GestureResponderEvent, Pressable, ScrollView, Text, View, useWindowDimensions } from 'react-native';

import { useCloud, useCloudClock } from './cloud-context';
import { useLaunchStep } from '../../platform/launch-step';
import { useSpace } from '../../space/space-context';
import { openGithub, useConnect } from './use-connect';
import { useFresh } from '../../space/use-fresh';
import { offerIntro, onDevice, phoneState } from './cloud-model';
import type { Device } from '../../copy/copy';
import { tabs, touched } from '../../copy/copy';
import { PANEL, shellFor } from '../../platform/layout';
import { LargeTitle } from '../../ui/phone';
import { usePalette, withAlpha } from '../../theme/palette';
import { ActionMenu } from '../../ui/action-menu';
import { Icon } from '../../ui/Icon';
import { Btn, Card, Foot, Group, IconButton, Row, Sec, prose } from '../../ui/kit';
import { Page } from '../../shell/page';
import { Dialog, Sheet, type Spot } from '../../ui/sheet';
import { WaitButton } from '../../ui/waits';
import { ConnectSheet, SendsSheet, Words } from './cloud-parts';
import { ChangeActions } from './cloud-open';
import { DeviceColumns, WideChange, WideDay, WideHeading } from './cloud-wide';
import { CloudQuestionCard, RemovedNotice } from './cloud-questions';

const copy = es.cloud;

/** The lists of the page, read again whenever the copy changes. */
function useLists(): { days: readonly CloudDay[] | null; deleted: readonly CloudDeletedTree[] } {
  const { space } = useSpace();
  const { status } = useCloud();
  const [lists, setLists] = useState<{ days: readonly CloudDay[] | null; deleted: readonly CloudDeletedTree[] }>({ days: null, deleted: [] });
  const [reading, returns] = useFresh();
  useEffect(() => {
    if (!space?.cloudChanges) return;
    Promise.all([space.cloudChanges(), space.cloudDeletedTrees()])
      .then(([days, deleted]) => setLists({ days: JSON.parse(days) as CloudDay[], deleted: JSON.parse(deleted) as CloudDeletedTree[] }))
      .catch(() => setLists({ days: [], deleted: [] }));
  }, [space, status.pending, status.caughtUpAt, status.state.type, reading, returns]);
  return lists;
}

/** The room the words of the state ask for, at the usual size of text, before the button goes under them. */
const WORDS = 170;

const OFFER = [
  { icon: 'cloud-upload', words: copy.alone },
  { icon: 'lock', words: copy.private },
  { icon: 'wifi-off', words: copy.offline },
] as const;

/** With no copy (iPhoneCopiaSinConectar, iPadCopiaSinConectar): what it is for, and the way in. */
function Offer({ ctl, device, wide }: { ctl: ReturnType<typeof useConnect>; device: Device; wide: boolean }) {
  const p = usePalette();
  const needs = ctl.offersGithub ? copy.needsGithub : copy.needs;
  const size = wide ? { text: 14, line: 22, icon: 16 } : { text: 15, line: 21, icon: 20 };
  return (
    <View testID="cloud-offer">
      <Words>{offerIntro(device)}</Words>
      <View style={{ marginTop: wide ? 22 : 14, gap: 10 }}>
        {OFFER.map((line) => (
          <View key={line.icon} style={{ flexDirection: 'row', alignItems: 'flex-start', gap: wide ? 10 : 12 }}>
            <View style={{ marginTop: 1 }}>
              <Icon name={line.icon} size={size.icon} color={p.moss} />
            </View>
            <Text style={{ flex: 1, fontSize: size.text, lineHeight: size.line, color: p.ink2 }}>{line.words}</Text>
          </View>
        ))}
      </View>
      {wide ? (
        <View style={{ flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', gap: 12, marginTop: 22 }}>
          <Btn small label={copy.connect} onPress={ctl.start} testID="cloud-connect" />
          <Text style={{ flexShrink: 1, fontSize: 12, lineHeight: 18, color: p.ink3 }}>{needs}</Text>
        </View>
      ) : (
        <>
          <Btn wide label={copy.connect} onPress={ctl.start} testID="cloud-connect" style={{ marginTop: 16 }} />
          <Foot>{needs}</Foot>
        </>
      )}
    </View>
  );
}

/** The ⋯ of the iPad's card: the menu opens where she touched. */
function More({ onPress }: { onPress: (at?: Spot) => void }) {
  const p = usePalette();
  const open = (event?: GestureResponderEvent) => onPress(event?.nativeEvent ? { x: event.nativeEvent.pageX, y: event.nativeEvent.pageY } : undefined);
  return (
    <Pressable testID="cloud-more" accessibilityRole="button" accessibilityLabel={copy.more} onPress={open} style={{ width: 44, height: 44, borderRadius: 22, alignItems: 'center', justifyContent: 'center' }}>
      <Icon name="ellipsis" size={20} color={p.ink2} />
    </Pressable>
  );
}

/** The state of the copy and its way out, or the offer to connect. */
function CopyState({ ctl, device, wide, onMore }: { ctl: ReturnType<typeof useConnect>; device: Device; wide: boolean; onMore: (at?: Spot) => void }) {
  const p = usePalette();
  const { status, catchUp } = useCloud();
  const now = useCloudClock();
  const view = phoneState(status, now, device);
  const { fontScale } = useWindowDimensions();
  if (!view) return <Offer ctl={ctl} device={device} wide={wide} />;
  // The ways out that are her own press on «Poner al día», each under its word.
  const words: Partial<Record<string, string>> = { retry: copy.state.retry, goOn: copy.bring.resume, none: copy.catchUp };
  const word = words[view.wayOut ?? 'none'];
  return (
    <Card testID="cloud-state" style={wide ? { marginTop: 6, paddingVertical: 8, paddingRight: 12 } : { marginTop: 4 }}>
      {/* The button stands at the right of the words while both fit, and under them when the text is large. */}
      <View style={{ flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', justifyContent: 'flex-end', gap: 12 }}>
        <View style={{ flexGrow: 1, flexShrink: 1, flexBasis: WORDS * fontScale, flexDirection: 'row', alignItems: 'center', gap: 12 }}>
          <Icon name={view.icon} size={22} color={p.moss} />
          <View style={{ flex: 1 }}>
            <Text accessibilityRole="header" style={{ fontSize: 17, lineHeight: 22, fontWeight: '600', color: p.ink }}>{view.title}</Text>
            {view.detail ? <Text style={{ marginTop: 2, fontSize: 13, lineHeight: 18, color: p.ink3 }}>{view.detail}</Text> : null}
          </View>
        </View>
        {word ? (
          <WaitButton small variant="secondary" label={word} doing={copy.catchUp} work={() => void catchUp()} busy={status.state.type === 'catchingUp'} testID="cloud-catch-up" />
        ) : null}
        {wide && !status.cut ? <More onPress={onMore} /> : null}
      </View>
      <View style={word ? null : { marginTop: 12, gap: 8 }}>
        {view.wayOut === 'signIn' ? <Btn small label={copy.state.enter} onPress={ctl.enterAgain} testID="cloud-enter" /> : null}
        {view.wayOut === 'gone' ? (
          <>
            <Btn small variant="secondary" label={copy.state.another} onPress={ctl.start} testID="cloud-another-copy" />
            <Btn small variant="quiet" label={copy.state.find} onPress={ctl.enterAgain} testID="cloud-find" />
          </>
        ) : null}
      </View>
    </Card>
  );
}

function LeftOut({ device }: { device: Device }) {
  const { status } = useCloud();
  return leftOutWords(status.leftOut).map((big) => (
    <Fragment key={big.title}>
      <Sec>{big.title}</Sec>
      <Group testID="cloud-left-out">
        {big.files.map((file) => (
          <Row key={file.path} icon="file-x" title={onDevice(file.why, device)} />
        ))}
      </Group>
    </Fragment>
  ));
}

function Devices({ device, wide }: { device: Device; wide: boolean }) {
  const { status } = useCloud();
  const now = useCloudClock();
  const devices = [...status.devices].sort((a, b) => Number(b.here) - Number(a.here));
  if (status.state.type === 'notConnected' || devices.length === 0) return null;
  const current = ['upToDate', 'catchingUp'].includes(status.state.type);
  const shown = devices.map((one) => ({
    id: one.id,
    icon: deviceIcon(one.here ? device : one.name, false),
    title: one.here ? onDevice(copy.thisMac, device) : one.name,
    meta: one.here && current ? copy.thisNow : fill(copy.upTo, { when: whenWords(one.at, now) }),
  }));
  if (wide) {
    return (
      <>
        <WideHeading>{copy.devices}</WideHeading>
        <DeviceColumns devices={shown} />
      </>
    );
  }
  return (
    <>
      <Sec>{copy.devices}</Sec>
      <Group testID="cloud-devices">
        {shown.map((one) => (
          <Row key={one.id} icon={one.icon} title={one.title} meta={one.meta} />
        ))}
      </Group>
    </>
  );
}

function useDetail(row: ChangeRow) {
  const { space } = useSpace();
  const [failed, setFailed] = useState(false);
  const [detail, setDetail] = useState<CloudChangeDetail | null>(null);
  useEffect(() => {
    if (!space || row.removedTree !== null) return;
    space.cloudChange(row.id, row.path).then(
      (text) => setDetail(JSON.parse(text) as CloudChangeDetail),
      () => setFailed(true),
    );
  }, [space, row.id, row.path, row.removedTree]);
  return { detail, failed, fail: () => setFailed(true) };
}

/** What another device brought to a text both wrote in, or what was added and taken out. */
function Changed({ row, detail }: { row: ChangeRow; detail: CloudChangeDetail }) {
  const p = usePalette();
  const { name } = useCloud();
  if (detail.joined.length) {
    return detail.joined.map((paragraph, at) => (
      <View key={at} style={{ marginTop: 10 }}>
        <Text style={{ fontSize: 13, color: p.ink3 }}>{onDevice(joinedFrom(paragraph.device), name as Device)}</Text>
        <Text style={[prose(false), { fontSize: 16, lineHeight: 25, color: p.ink }]}>{asRead(paragraph.text)}</Text>
      </View>
    ));
  }
  const told = changeWords(row, detail);
  if (!told) return <Words>{copy.change_.unread}</Words>;
  const face = told.data ? { fontSize: 15, lineHeight: 21 } : [prose(false), { fontSize: 16, lineHeight: 25 }];
  const marks = { add: { backgroundColor: withAlpha(p.mossRgb, 0.18) }, del: { textDecorationLine: 'line-through', color: p.del } } as const;
  return (
    <View>
      {told.lines.map((pieces, at) => (
        <Text key={at} style={[face, { marginTop: 10, color: p.ink }]}>
          {pieces.map((piece, index) => (
            <Text key={index} style={piece.mark ? marks[piece.mark] : undefined}>
              {piece.text}
            </Text>
          ))}
        </Text>
      ))}
    </View>
  );
}

function TreeGone({ why, tree, onRecover }: { why: string; tree: CloudDeletedTree | undefined; onRecover: (folder: string) => void }) {
  return (
    <>
      <Words>{why}</Words>
      {tree ? <Btn wide variant="secondary" label={copy.change_.recover} onPress={() => onRecover(tree.folder)} testID="cloud-recover" style={{ marginTop: 12 }} /> : null}
    </>
  );
}

function Detail({ row, deleted, closable, onClose }: { row: ChangeRow; deleted: readonly CloudDeletedTree[]; closable: boolean; onClose: () => void }) {
  const p = usePalette();
  const { space } = useSpace();
  const { refresh } = useCloud();
  const now = useCloudClock();
  const { detail, failed, fail } = useDetail(row);
  const recover = (folder: string) => void space?.recoverTree(folder).then(onClose, fail).then(refresh);
  return (
    <View testID="cloud-detail">
      <View style={{ flexDirection: 'row', alignItems: 'flex-start' }}>
        <View style={{ flex: 1 }}>
          <Text style={{ fontSize: 13, color: p.ink3 }}>{`${row.device} · ${changeWhen(row.at, now)}`}</Text>
          <Text accessibilityRole="header" style={[prose(false, 24), { fontSize: 24, lineHeight: 30, color: p.ink }]}>{row.title}</Text>
          <Text style={{ fontSize: 13, color: p.ink3 }}>{row.sub}</Text>
        </View>
        {closable ? <IconButton name="x" label={touched.close} color={p.ink2} onPress={onClose} testID="change-close" /> : null}
      </View>
      {failed ? <Words>{copy.change_.failed}</Words> : null}
      {row.removedTree !== null ? <TreeGone why={removedWhy(row)} tree={deleted.find((one) => one.folder === row.removedTree)} onRecover={recover} /> : null}
      {row.removedTree === null && detail ? (
        <View style={{ marginTop: 12, paddingTop: 2, paddingBottom: 12, borderTopWidth: 1, borderBottomWidth: 1, borderColor: p.line }}>
          <Changed row={row} detail={detail} />
        </View>
      ) : null}
      {row.removedTree === null ? <ChangeActions row={row} wide={!closable} onClose={onClose} /> : null}
    </View>
  );
}

/** The rows of one day: a card on the iPhone, a plain list on the iPad. */
function Day({ group, device, chosen, wide, onPick }: { group: ReturnType<typeof changeGroups>[number]; device: Device; chosen: string | null; wide: boolean; onPick: (row: ChangeRow) => void }) {
  const icon = (row: ChangeRow) => deviceIcon(row.here ? device : row.device, false);
  if (wide) {
    return (
      <View>
        <WideDay>{group.day}</WideDay>
        {group.rows.map((row) => (
          <WideChange key={row.key} row={row} detail={onDevice(row.sub, device)} device={icon(row)} chosen={row.key === chosen} onPress={() => onPick(row)} />
        ))}
      </View>
    );
  }
  return (
    <View>
      <Sec>{group.day}</Sec>
      <Group>
        {group.rows.map((row) => (
          <Row key={row.key} icon={row.icon} title={row.title} detail={onDevice(row.sub, device)} metaIcon={icon(row)} meta={clockOf(row.at).time} current={row.key === chosen} onPress={() => onPick(row)} testID={`change-${row.key}`} />
        ))}
      </Group>
    </View>
  );
}

function Changes({ days, device, chosen, wide, onPick }: { days: readonly CloudDay[] | null; device: Device; chosen: string | null; wide: boolean; onPick: (row: ChangeRow) => void }) {
  const p = usePalette();
  const { status } = useCloud();
  const now = useCloudClock();
  const connected = status.state.type !== 'notConnected';
  const groups = useMemo(() => {
    const all = days ? changeGroups(days, now) : [];
    // With no copy there is one device: the list is what was done here.
    return connected ? all : all.map((group) => ({ ...group, rows: group.rows.filter((row) => row.here) })).filter((group) => group.rows.length > 0);
  }, [days, now, connected]);
  const rows = groups.flatMap((group) => group.rows);
  const heading = connected ? copy.changes : onDevice(copy.changesHere, device);
  useLaunchStep('change', (at) => rows[Number(at)] && onPick(rows[Number(at)]!), rows.length > 0);
  return (
    <View testID="cloud-changes">
      {wide ? (
        <WideHeading>{heading}</WideHeading>
      ) : (
        <Text accessibilityRole="header" style={{ marginTop: 22, marginBottom: 2, marginHorizontal: 4, fontSize: 17, fontWeight: '600', color: p.ink }}>
          {heading}
        </Text>
      )}
      {days && groups.length === 0 ? (
        <View style={{ marginHorizontal: 4 }}>
          <Words>{copy.none}</Words>
          <Foot style={{ marginHorizontal: 0 }}>{copy.noneWhy}</Foot>
        </View>
      ) : null}
      {groups.map((group) => (
        <Day key={group.day} group={group} device={device} chosen={chosen} wide={wide} onPick={onPick} />
      ))}
    </View>
  );
}

function useMenu(ctl: ReturnType<typeof useConnect>) {
  const { space } = useSpace();
  const { status, refresh } = useCloud();
  const [at, setAt] = useState<Spot | null>(null);
  const [sends, setSends] = useState(false);
  const [leaving, setLeaving] = useState(false);
  const { width } = useWindowDimensions();
  const disconnect = useCallback(() => {
    setLeaving(false);
    void space?.disconnectCloud().then(refresh, refresh);
  }, [space, refresh]);
  const actions = [
    { label: copy.sends.title, onPress: () => setSends(true), testID: 'cloud-sends' },
    ...(status.github ? [{ label: copy.viewCopy, onPress: () => void openGithub(space, 'copy'), testID: 'cloud-view' }] : []),
    { label: copy.change, onPress: ctl.start, testID: 'cloud-change' },
    { label: copy.disconnect, onPress: () => setLeaving(true), testID: 'cloud-disconnect' },
  ];
  return { at, open: (where?: Spot) => setAt(where ?? { x: width - 8, y: 90 }), close: () => setAt(null), actions, sends, hideSends: () => setSends(false), leaving, stay: () => setLeaving(false), disconnect };
}

function Disconnect({ menu }: { menu: ReturnType<typeof useMenu> }) {
  const p = usePalette();
  const { status, name } = useCloud();
  if (!menu.leaving) return null;
  const words = copy.disconnect_;
  return (
    <Dialog onClose={menu.stay} testID="disconnect-dialog">
      <Text accessibilityRole="header" style={{ fontSize: 17, fontWeight: '600', color: p.ink }}>{words.title}</Text>
      <Words>{onDevice(status.github ? copy.github.disconnectBody : words.body, name as Device)}</Words>
      <View style={{ flexDirection: 'row', justifyContent: 'flex-end', gap: 8, marginTop: 14 }}>
        <Btn small variant="quiet" label={words.cancel} onPress={menu.stay} testID="disconnect-cancel" />
        <Btn small label={words.confirm} onPress={menu.disconnect} testID="disconnect-confirm" />
      </View>
    </Dialog>
  );
}

/** What lies over the page: the change in a sheet on the iPhone, connecting, the menu and what it opens. */
function Over({ ctl, menu, sheet, onClose }: { ctl: ReturnType<typeof useConnect>; menu: ReturnType<typeof useMenu>; sheet: ReactNode; onClose: () => void }) {
  return (
    <>
      {sheet ? (
        <Sheet onClose={onClose} testID="change-sheet">
          {sheet}
        </Sheet>
      ) : null}
      <ConnectSheet ctl={ctl} />
      {menu.at ? <ActionMenu at={menu.at} actions={menu.actions} onClose={menu.close} testID="cloud-menu" /> : null}
      {menu.sends ? <SendsSheet onClose={menu.hideSends} /> : null}
      <Disconnect menu={menu} />
    </>
  );
}

/** The iPad's title over the column, and under it, once there is a copy, what it is for. */
function Heading({ device, connected }: { device: Device; connected: boolean }) {
  const p = usePalette();
  return (
    <View style={{ marginBottom: connected ? 14 : 4 }}>
      <View style={{ marginHorizontal: -20 }}>
        <LargeTitle>{copy.title}</LargeTitle>
      </View>
      {connected ? <Text style={{ fontSize: 15, lineHeight: 20, color: p.ink3 }}>{onDevice(copy.lead, device)}</Text> : null}
    </View>
  );
}

/** The iPad's column of the change she touched. */
function ChangePanel({ children }: { children: ReactNode }) {
  const p = usePalette();
  return (
    <ScrollView testID="change-panel" style={{ flexGrow: 0, width: PANEL, backgroundColor: p.window, borderLeftWidth: 1, borderLeftColor: p.line }} contentContainerStyle={{ paddingVertical: 22, paddingHorizontal: 20 }}>
      {children}
    </ScrollView>
  );
}

export function CloudScreen() {
  const { width } = useWindowDimensions();
  const wide = shellFor(width) === 'sidebar';
  const { status, name } = useCloud();
  const device = name as Device;
  const { reading } = useSpace();
  const connected = status.state.type !== 'notConnected';
  const ctl = useConnect();
  const menu = useMenu(ctl);
  useLaunchStep('connect', ctl.start);
  useLaunchStep('connect-next', () => void ctl.next(), ctl.step === 'where');
  const { days, deleted } = useLists();
  const [picked, setPicked] = useState<ChangeRow | null>(null);
  const unpick = () => setPicked(null);
  const detail = picked ? <Detail key={picked.key} row={picked} deleted={deleted} closable={!wide} onClose={unpick} /> : null;
  return (
    <Page
      testID="cloud-page"
      // On the iPad the title is the page's, over its column (iPadCopia), and the bar only says the way back.
      title={wide ? '' : copy.title}
      // The iPad's way back names the space; its ⋯ is in the card (iPadCopia), the iPhone's in the bar.
      back={{ label: wide ? reading?.author || es.library.heading : tabs.tu, onPress: () => router.back() }}
      actions={connected && !status.cut && !wide ? [{ label: copy.more, icon: 'ellipsis', onPress: () => menu.open(), testID: 'cloud-more' }] : []}
      max={wide ? 656 : 560}
      gutter={32}
      wideBack
      centered
      paper={wide}
      panel={wide && detail ? <ChangePanel>{detail}</ChangePanel> : null}
      over={
        <>
          <Over ctl={ctl} menu={menu} sheet={wide ? null : detail} onClose={unpick} />
          <RemovedNotice />
        </>
      }
    >
      {wide ? <Heading device={device} connected={connected} /> : null}
      <CopyState ctl={ctl} device={device} wide={wide} onMore={menu.open} />
      {status.questions.map((question) => (
        <CloudQuestionCard key={question.id} question={question} />
      ))}
      <LeftOut device={device} />
      <Devices device={device} wide={wide} />
      <Changes days={days} device={device} chosen={picked?.key ?? null} wide={wide} onPick={setPicked} />
    </Page>
  );
}
