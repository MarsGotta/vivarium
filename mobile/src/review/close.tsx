// P11 «Cerrar ciclo»: what changed when the part was published, to be accepted or rejected one by one before the version is kept. On the
// iPhone it is a full screen with «Más tarde» and «Terminar»; on the iPad a sheet in the middle that lets the part be seen behind. The
// proposals are the ones a run of the AI prepared and the engine saved, on the Mac: they are read from it and none is made here.
// Accepting has the Mac write the exact words shown under the row, and «Terminar» has it keep the version (`use-close.ts`).
import { useMemo, useState, type RefObject } from 'react';
import { Pressable, ScrollView, Text, TextInput, View, useWindowDimensions } from 'react-native';
import type { CycleClose } from '@engine/bindings';
import { es } from '@ui/copy/es';

import { closeGroups, closeState, countLine, mayFinish, preparedLine, subLine, versionLine, type CloseItem } from '../model/close';
import { close as words } from '../model/copy';
import { shellFor } from '../model/layout';
import { NavBar } from '../shell/phone';
import { usePalette, withAlpha } from '../theme/palette';
import { Group, Sec, Foot } from '../ui/kit';
import { Icon } from '../ui/Icon';
import { TextButton } from '../ui/roots-kit';
import { Rows } from '../ui/skeletons';
import { AnswerWait, WaitButton, WaitIcon } from '../ui/waits';
import { Pill } from './comments';
import { AppModal } from '../ui/modal';
import { useInsets } from '../ui/insets';
import { useHeldText } from '../lib/held-text';
import { usePress, type Work } from '../lib/use-wait';
import { useClose, type CloseController } from './use-close';

export interface CloseProps {
  readonly visible: boolean;
  readonly work: string;
  readonly part: string;
  /** «Parte (III)». */
  readonly label: string;
  readonly gender: 'masculine' | 'feminine';
  readonly published: boolean;
  /** Saves what she typed before the Mac is asked. */
  readonly saver?: RefObject<{ flush(): Promise<unknown> } | null>;
  readonly onClose: () => void;
}

/** `.vm-yn`: the two round buttons of a proposal, to reject it and to accept it. */
function Choice({ id, saving, onReject, onAccept }: { id: string; saving: boolean; onReject: () => void; onAccept: Work }) {
  const p = usePalette();
  const button = (name: 'x' | 'check', label: string, work: Work, ok: boolean) => (
    <WaitIcon
      testID={`${ok ? 'accept' : 'reject'}-${id}`}
      name={name}
      size={18}
      color={ok ? p.mossInk : p.ink2}
      label={label}
      disabled={saving}
      work={work}
      style={{ backgroundColor: ok ? p.mossTint : p.sunk }}
    />
  );
  return (
    <View style={{ flexDirection: 'row', gap: 4 }}>
      {button('x', es.cycleClose.reject, onReject, false)}
      {button('check', es.cycleClose.accept, onAccept, true)}
    </View>
  );
}

function ItemRow({ item, first, saving, onAccept, onReject }: { item: CloseItem; first: boolean; saving: boolean; onAccept: Work; onReject: (reason: string | null) => Promise<boolean> }) {
  const p = usePalette();
  const [rejecting, setRejecting] = useState(false);
  // Held outside the field: the close is a sheet on the iPad and a whole screen on the iPhone, two views a change of width swaps.
  const [reason, setReason] = useHeldText(`close-reason:${item.id}`);
  const decided = item.status !== 'pending';
  // What is still hers to decide shows the exact text it would write without being asked.
  const [open, setOpen] = useState(!decided);
  return (
    <View style={{ borderTopWidth: first ? 0 : 1, borderTopColor: p.line }}>
      <Pressable
        testID={`proposal-${item.id}`}
        accessibilityRole="button"
        accessibilityState={{ expanded: open }}
        accessibilityHint={open ? undefined : es.cycleClose.markdown.split(' {')[0]}
        onPress={() => setOpen(!open)}
        style={{ minHeight: 44, paddingVertical: 10, paddingHorizontal: 16, flexDirection: 'row', alignItems: 'center', gap: 12 }}
      >
        <View style={{ flex: 1, minWidth: 0 }}>
          <Text numberOfLines={2} style={{ fontSize: 17, lineHeight: 22, color: p.ink }}>
            {item.title}
          </Text>
          <Text numberOfLines={open ? undefined : 2} style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>
            {item.detail}
          </Text>
        </View>
        {decided ? (
          <Text style={{ fontSize: 14, fontWeight: '500', color: item.status === 'accepted' ? p.moss : p.ink3 }}>
            {item.status === 'accepted' ? es.cycleClose.accepted : es.cycleClose.rejected}
          </Text>
        ) : (
          <Choice id={item.id} saving={saving} onAccept={onAccept} onReject={() => setRejecting(true)} />
        )}
      </Pressable>
      {open ? (
        <Text testID={`raw-${item.id}`} style={{ paddingHorizontal: 16, paddingBottom: 10, fontSize: 12, lineHeight: 17, color: p.ink3 }}>
          {item.rawLine}
        </Text>
      ) : null}
      {rejecting && !decided ? (
        <View style={{ paddingHorizontal: 16, paddingBottom: 12, gap: 8 }}>
          <TextInput
            testID={`reason-${item.id}`}
            accessibilityLabel={es.cycleClose.reason}
            placeholder={words.reasonPlaceholder}
            placeholderTextColor={p.ink3}
            value={reason}
            onChangeText={setReason}
            multiline
            style={{ minHeight: 44, paddingHorizontal: 12, paddingVertical: 8, borderRadius: 10, backgroundColor: p.sunk, fontSize: 16, color: p.ink }}
          />
          <View style={{ flexDirection: 'row', gap: 6 }}>
            <WaitButton
              small
              variant="secondary"
              label={words.confirmReject}
              doing={words.confirmReject}
              disabled={saving}
              // What she wrote stays while the Mac has not taken it.
              work={async () => void ((await onReject(reason.trim() || null)) && setReason(''))}
              testID={`reject-confirm-${item.id}`}
            />
            <Pill label={words.cancel} variant="quiet" onPress={() => setRejecting(false)} />
          </View>
        </View>
      ) : null}
    </View>
  );
}

function Groups({ close, saving, ctl }: { close: CycleClose; saving: boolean; ctl: CloseController }) {
  const groups = useMemo(() => closeGroups(close), [close]);
  return (
    <>
      {groups.map((group, index) => (
        <View key={group.key}>
          <Sec first={index === 0} more={group.acceptable ? es.cycleClose.acceptGroup : undefined} onMore={group.acceptable && !saving ? () => void ctl.decide(group.items.filter((item) => item.status === 'pending').map((item) => item.id), { kind: 'accept', edited: null }) : undefined} testID={`accept-group-${group.key}`}>
            {group.items.length > 1 || group.key === 'roots' ? `${group.title} · ${group.items.length}` : group.title}
          </Sec>
          <Group>
            {group.items.map((item, at) => (
              <ItemRow
                key={item.id}
                item={item}
                first={at === 0}
                saving={saving}
                onAccept={async () => void (await ctl.decide([item.id], { kind: 'accept', edited: null }))}
                onReject={(reason) => ctl.decide([item.id], { kind: 'reject', reason })}
              />
            ))}
          </Group>
        </View>
      ))}
    </>
  );
}

function Note({ children }: { children: string }) {
  const p = usePalette();
  return (
    <Text testID="close-note" accessibilityLiveRegion="polite" style={{ marginTop: 12, marginHorizontal: 4, fontSize: 15, lineHeight: 21, color: p.ink2 }}>
      {children}
    </Text>
  );
}

/** Before there is a close to show: it is asked for, it is being prepared, or the Mac did not say. */
function Pending({ ctl }: { ctl: CloseController }) {
  if (!ctl.answer && ctl.trouble) {
    return (
      <>
        <Note>{ctl.trouble}</Note>
        {/* A Mac that is away is asked again by itself when it comes back. */}
        {ctl.away ? null : (
          <View style={{ marginTop: 12, marginHorizontal: 4 }}>
            <WaitButton small variant="secondary" label={es.waits.retry} doing={words.asking} work={ctl.read} testID="close-retry" />
          </View>
        )}
      </>
    );
  }
  if (!ctl.answer) {
    return (
      <AnswerWait key="asking" who={es.waits.mac} title={words.asking} testID="close-asking" style={{ marginTop: 8 }}>
        <Rows count={3} icon={false} />
      </AnswerWait>
    );
  }
  // The screen asks how it goes every few seconds, and she may leave: the Mac goes on.
  return (
    <AnswerWait key="running" who={es.waits.mac} title={es.cycleClose.running} beat={ctl.answer} testID="close-running" style={{ marginTop: 8 }}>
      <Rows count={3} icon={false} />
    </AnswerWait>
  );
}

function Body({ ctl }: { ctl: CloseController }) {
  const p = usePalette();
  if (!ctl.answer || ctl.answer.running) return <Pending ctl={ctl} />;
  const { close } = ctl.answer;
  const state = closeState(close);
  const problem = ctl.trouble ?? preparedLine(ctl.answer);
  return (
    <>
      {state === 'waiting' ? (
        <View testID="close-waiting" style={{ marginTop: 4, gap: 12 }}>
          <Text style={{ fontSize: 15, lineHeight: 21, color: p.ink2 }}>{words.waiting}</Text>
          <WaitButton small label={words.prepare} doing={words.prepare} variant="secondary" disabled={ctl.saving} work={ctl.prepare} testID="close-prepare" />
        </View>
      ) : close.proposals.length === 0 ? (
        <Text style={{ marginTop: 4, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{es.cycleClose.empty}</Text>
      ) : (
        <Groups close={close} saving={ctl.saving} ctl={ctl} />
      )}
      {problem ? <Note>{problem}</Note> : null}
      {close.proposals.length > 0 ? <Foot>{countLine(close)}</Foot> : null}
      {!close.keepsVersions ? <Foot>{words.noVersions}</Foot> : null}
      {close.keepsVersions && state === 'prepared' ? <Foot>{words.version}</Foot> : null}
    </>
  );
}

export function CycleClose(props: CloseProps) {
  const p = usePalette();
  const insets = useInsets();
  const { width, height } = useWindowDimensions();
  const ctl = useClose(props);
  const wide = shellFor(width) === 'sidebar';
  const finishing = ctl.answer !== null && mayFinish(ctl.answer);
  const finish = usePress(async () => {
    if (await ctl.finish()) props.onClose();
  });
  const version = ctl.answer?.close.version ?? '';
  const sub = subLine(props.label, props.published, props.gender);

  if (wide) {
    return (
      <AppModal visible={props.visible} transparent animationType="fade" onRequestClose={props.onClose}>
        <Pressable accessibilityLabel={words.later} onPress={props.onClose} style={{ position: 'absolute', top: 0, left: 0, right: 0, bottom: 0, backgroundColor: withAlpha(p.scrimRgb, 0.28) }} />
        <View pointerEvents="box-none" style={{ position: 'absolute', top: 70, bottom: 40, left: 0, right: 0, alignItems: 'center' }}>
          <View
            testID="close-sheet"
            style={{ width: Math.min(620, width - 48), maxHeight: height - 110, flex: 1, backgroundColor: p.window, borderRadius: 16, overflow: 'hidden', boxShadow: `0 24px 60px -12px ${withAlpha(p.shadowRgb, 0.35)}` }}
          >
            <View style={{ height: 50, flexDirection: 'row', alignItems: 'center', paddingHorizontal: 12 }}>
              <View style={{ flex: 1, alignItems: 'flex-start' }}>
                <Pressable testID="close-later" accessibilityRole="button" accessibilityLabel={words.later} onPress={props.onClose} style={{ minHeight: 44, paddingHorizontal: 8, justifyContent: 'center' }}>
                  <Text style={{ fontSize: 17, color: p.moss }}>{words.later}</Text>
                </Pressable>
              </View>
              <Text accessibilityRole="header" style={{ fontSize: 17, fontWeight: '600', color: p.ink }}>
                {words.title}
              </Text>
              <View style={{ flex: 1, alignItems: 'flex-end' }}>
                <TextButton label={words.finish} onPress={finish.press} busy={finish.state.kind === 'waiting'} disabled={!finishing || ctl.saving} testID="close-finish" />
              </View>
            </View>
            <ScrollView contentContainerStyle={{ paddingHorizontal: 20, paddingBottom: 20 }}>
              <Text style={{ marginHorizontal: 4, marginBottom: 4, fontSize: 13, lineHeight: 18, color: p.ink3 }}>{version ? versionLine(props.label, props.published, props.gender, version) : sub}</Text>
              <Body ctl={ctl} />
            </ScrollView>
          </View>
        </View>
      </AppModal>
    );
  }

  return (
    <AppModal visible={props.visible} animationType="slide" presentationStyle="fullScreen" onRequestClose={props.onClose}>
      <View testID="close-screen" style={{ flex: 1, backgroundColor: p.window, paddingTop: insets.top }}>
        <NavBar
          back={{ label: words.later, onPress: props.onClose }}
          title={
            <Text accessibilityRole="header" numberOfLines={1} style={{ fontSize: 17, fontWeight: '600', color: p.ink }}>
              {words.title}
            </Text>
          }
          actions={<TextButton label={words.finish} onPress={finish.press} busy={finish.state.kind === 'waiting'} disabled={!finishing || ctl.saving} testID="close-finish" />}
        />
        <Text style={{ marginTop: -6, marginHorizontal: 20, marginBottom: 10, fontSize: 14, lineHeight: 20, color: p.ink3 }}>{sub}</Text>
        <ScrollView contentContainerStyle={{ paddingHorizontal: 16, paddingBottom: Math.max(insets.bottom, 16) + 8 }}>
          <Body ctl={ctl} />
        </ScrollView>
      </View>
    </AppModal>
  );
}
