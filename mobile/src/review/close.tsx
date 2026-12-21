// P11 «Cerrar ciclo»: what changed when the part was published, to be accepted or rejected one by one before the version is kept. On the
// iPhone it is a full screen with «Más tarde» and «Terminar»; on the iPad a sheet in the middle that lets the part be seen behind. The
// proposals are the ones a run of the AI prepared and the engine saved (on the Mac); none is made here. Accepting writes the exact words
// shown under the row, through the store. «Terminar» keeps the version, which on the phone is a snapshot that waits for the Mac.
import { useCallback, useEffect, useMemo, useState } from 'react';
import { Pressable, ScrollView, Text, TextInput, View, useWindowDimensions } from 'react-native';
import type { Space } from 'vivarium-bridge';

/** What `Space.open` returns: the bridge's handle on an open author space. */
type SpaceHandle = ReturnType<typeof Space.open>;
import type { CloseDecision, CycleClose } from '@engine/bindings';
import { es } from '@ui/copy/es';

import { attempt } from '../lib/review-bridge';
import { canFinish, closeGroups, closeState, countLine, subLine, versionLine, type CloseItem } from '../model/close';
import { ai as aiWords, close as words } from '../model/copy';
import { shellFor } from '../model/layout';
import { NavBar } from '../shell/phone';
import { usePalette, withAlpha } from '../theme/palette';
import { Group, Sec, Foot } from '../ui/kit';
import { Icon } from '../ui/Icon';
import { TextButton } from '../ui/roots-kit';
import { Pill } from './comments';
import { AppModal } from '../ui/modal';
import { useInsets } from '../ui/insets';
import { useHeldText } from '../lib/held-text';

export interface CloseProps {
  readonly visible: boolean;
  readonly space: SpaceHandle | null;
  readonly work: string;
  readonly part: string;
  /** «Parte (III)». */
  readonly label: string;
  readonly gender: 'masculine' | 'feminine';
  readonly published: boolean;
  readonly onClose: () => void;
  /** «Preparar con la IA»: asks the Mac's team through the chat. */
  readonly onAsk?: (text: string) => void;
}

type Failure = 'stale' | 'failed' | 'pending' | 'version' | null;

function useClose({ space, work, part }: Pick<CloseProps, 'space' | 'work' | 'part'>) {
  const [close, setClose] = useState<CycleClose | null>(null);
  const [unreadable, setUnreadable] = useState(false);
  const [failure, setFailure] = useState<Failure>(null);
  const [saving, setSaving] = useState(false);
  const read = useCallback((): CycleClose | null => {
    if (!space) return null;
    const out = attempt<CycleClose>(() => space.cycleClose(work, part));
    if (out.kind === 'done') {
      setClose(out.value);
      setUnreadable(false);
      return out.value;
    }
    setUnreadable(true);
    return null;
  }, [space, work, part]);
  useEffect(() => {
    read();
  }, [read]);

  const decide = useCallback(
    (ids: readonly string[], choice: CloseDecision): void => {
      if (!space || saving) return;
      setSaving(true);
      setFailure(null);
      try {
        for (const id of ids) {
          const out = attempt<null>(() => space.decideCycleClose(work, part, id, JSON.stringify(choice)));
          if (out.kind !== 'done') {
            setFailure(out.kind === 'stale' ? 'stale' : 'failed');
            break;
          }
        }
      } finally {
        read();
        setSaving(false);
      }
    },
    [space, work, part, saving, read],
  );

  const finish = useCallback((): boolean => {
    if (!space || saving) return false;
    if (close?.proposals.some((item) => item.status === 'pending')) {
      setFailure('pending');
      return false;
    }
    setSaving(true);
    setFailure(null);
    try {
      const out = attempt<null>(() => space.finishCycleClose(work, part));
      if (out.kind !== 'done') {
        setFailure('version');
        return false;
      }
      return true;
    } finally {
      setSaving(false);
    }
  }, [space, work, part, saving, close]);

  return { close, unreadable, failure, saving, decide, finish };
}

/** `.vm-yn`: the two round buttons of a proposal, to reject it and to accept it. */
function Choice({ id, saving, onReject, onAccept }: { id: string; saving: boolean; onReject: () => void; onAccept: () => void }) {
  const p = usePalette();
  const button = (name: 'x' | 'check', label: string, onPress: () => void, ok: boolean) => (
    <Pressable
      testID={`${ok ? 'accept' : 'reject'}-${id}`}
      accessibilityRole="button"
      accessibilityLabel={label}
      accessibilityState={{ disabled: saving }}
      disabled={saving}
      onPress={onPress}
      style={{ width: 36, height: 36, borderRadius: 18, alignItems: 'center', justifyContent: 'center', backgroundColor: ok ? p.mossTint : p.sunk, opacity: saving ? 0.5 : 1 }}
    >
      <Icon name={name} size={18} color={ok ? p.mossInk : p.ink2} />
    </Pressable>
  );
  return (
    <View style={{ flexDirection: 'row', gap: 4 }}>
      {button('x', es.cycleClose.reject, onReject, false)}
      {button('check', es.cycleClose.accept, onAccept, true)}
    </View>
  );
}

function ItemRow({ item, first, saving, onAccept, onReject }: { item: CloseItem; first: boolean; saving: boolean; onAccept: () => void; onReject: (reason: string | null) => void }) {
  const p = usePalette();
  const [rejecting, setRejecting] = useState(false);
  // Held outside the field: the close is a sheet on the iPad and a whole screen on the iPhone, two views a change of width swaps.
  const [reason, setReason] = useHeldText(`close-reason:${item.id}`);
  const [open, setOpen] = useState(false);
  const decided = item.status !== 'pending';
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
            <Pill label={words.confirmReject} variant="secondary" disabled={saving} onPress={() => {
                onReject(reason.trim() || null);
                setReason('');
              }} testID={`reject-confirm-${item.id}`} />
            <Pill label={words.cancel} variant="quiet" onPress={() => setRejecting(false)} />
          </View>
        </View>
      ) : null}
    </View>
  );
}

function Groups({ close, saving, ctl }: { close: CycleClose; saving: boolean; ctl: ReturnType<typeof useClose> }) {
  const groups = useMemo(() => closeGroups(close), [close]);
  return (
    <>
      {groups.map((group, index) => (
        <View key={group.key}>
          <Sec first={index === 0} more={group.acceptable ? es.cycleClose.acceptGroup : undefined} onMore={group.acceptable ? () => ctl.decide(group.items.filter((item) => item.status === 'pending').map((item) => item.id), { kind: 'accept', edited: null }) : undefined} testID={`accept-group-${group.key}`}>
            {group.items.length > 1 || group.key === 'roots' ? `${group.title} · ${group.items.length}` : group.title}
          </Sec>
          <Group>
            {group.items.map((item, at) => (
              <ItemRow
                key={item.id}
                item={item}
                first={at === 0}
                saving={saving}
                onAccept={() => ctl.decide([item.id], { kind: 'accept', edited: null })}
                onReject={(reason) => ctl.decide([item.id], { kind: 'reject', reason })}
              />
            ))}
          </Group>
        </View>
      ))}
    </>
  );
}

const FAILURES: Record<Exclude<Failure, null>, string> = {
  stale: es.cycleClose.stale,
  failed: es.cycleClose.decisionFailed,
  pending: es.cycleClose.pendingBeforeFinish,
  version: es.cycleClose.versionFailed,
};

function Body({ props, ctl }: { props: CloseProps; ctl: ReturnType<typeof useClose> }) {
  const p = usePalette();
  const { close } = ctl;
  if (ctl.unreadable || !close) return <Text style={{ marginTop: 24, textAlign: 'center', fontSize: 15, color: p.ink3 }}>{words.missing}</Text>;
  const state = closeState(close);
  return (
    <>
      {state === 'waiting' ? (
        <View testID="close-waiting" style={{ marginTop: 4, gap: 12 }}>
          <Text style={{ fontSize: 15, lineHeight: 21, color: p.ink2 }}>{words.waiting}</Text>
          <Pill label={words.prepare} variant="secondary" disabled={!props.onAsk} onPress={() => props.onAsk?.(aiWords.entry.close)} testID="close-prepare" />
        </View>
      ) : close.proposals.length === 0 ? (
        <Text style={{ marginTop: 4, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{es.cycleClose.empty}</Text>
      ) : (
        <Groups close={close} saving={ctl.saving} ctl={ctl} />
      )}
      {ctl.failure ? (
        <Text accessibilityLiveRegion="polite" style={{ marginTop: 12, marginHorizontal: 4, fontSize: 14, color: p.ink2 }}>
          {FAILURES[ctl.failure]}
        </Text>
      ) : null}
      {close.proposals.length > 0 ? <Foot>{countLine(close)}</Foot> : null}
      {!close.keepsVersions ? <Foot>{words.noVersions}</Foot> : null}
      {close.keepsVersions && state === 'prepared' ? <Foot>{words.version}</Foot> : null}
      <Text style={{ display: 'none' }}>{props.part}</Text>
    </>
  );
}

export function CycleClose(props: CloseProps) {
  const p = usePalette();
  const insets = useInsets();
  const { width, height } = useWindowDimensions();
  const ctl = useClose(props);
  const wide = shellFor(width) === 'sidebar';
  const finishing = ctl.close !== null && canFinish(ctl.close);
  const finish = () => {
    if (ctl.finish()) props.onClose();
  };
  const version = ctl.close?.version ?? '';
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
                <TextButton label={words.finish} onPress={finish} disabled={!finishing || ctl.saving} testID="close-finish" />
              </View>
            </View>
            <ScrollView contentContainerStyle={{ paddingHorizontal: 20, paddingBottom: 20 }}>
              <Text style={{ marginHorizontal: 4, marginBottom: 4, fontSize: 13, lineHeight: 18, color: p.ink3 }}>{versionLine(props.label, props.published, props.gender, version)}</Text>
              <Body props={props} ctl={ctl} />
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
          actions={<TextButton label={words.finish} onPress={finish} disabled={!finishing || ctl.saving} testID="close-finish" />}
        />
        <Text style={{ marginTop: -6, marginHorizontal: 20, marginBottom: 10, fontSize: 14, lineHeight: 20, color: p.ink3 }}>{sub}</Text>
        <ScrollView contentContainerStyle={{ paddingHorizontal: 16, paddingBottom: Math.max(insets.bottom, 16) + 8 }}>
          <Body props={props} ctl={ctl} />
        </ScrollView>
      </View>
    </AppModal>
  );
}
