// P3 Nuevo árbol: the tree started by conversing, as the boards draw it. The kind and the name come first (the engine needs them
// before any turn, as the desktop's first step); then the kit's opening question, her turns and the replies her Mac's team writes,
// each with the roots it proposed to accept or discard with their exact words. The iPhone ends the conversation with the card that
// says how the tree would start; the iPad keeps «Lo que va saliendo» beside it. Away from the Mac her turns wait with «Esperando a tu
// Mac», and the Semilla can be written by hand («Seguir sin IA»), as the desktop offers when no AI is connected.
import { router, useLocalSearchParams } from 'expo-router';
import { useEffect, useRef, useState } from 'react';
import { KeyboardAvoidingView, Pressable, ScrollView, Text, View, useWindowDimensions } from 'react-native';
import { es } from '@ui/copy/es';

import { useNewTree, type NewTreeController } from './use-new-tree';
import { useLaunchStep } from '../../../platform/launch-step';
import { useSpace } from '../../../space/space-context';
import type { Work } from '../../../platform/use-wait';
import { standingLine } from '../../team/ai';
import { shellFor } from '../../../platform/layout';
import { changedFields, formChips, hasZeed, liveRoots, sideRows, summary, threadTurns } from './new-tree';
import { newTreeWords as words } from '../../../copy/new-tree-copy';
import type { Outcome } from '../../../platform/waits';
import { usePalette } from '../../../theme/palette';
import '../../../ui/icons';
import { Btn, Group, Row, Sec } from '../../../ui/kit';
import { Lines } from '../../../ui/skeletons';
import { AnswerWait, WaitButton } from '../../../ui/waits';
import { Bubble, Composer, Kinds, KindsGaps, NameField, RootIdea, SeedSheet, StartCard, Turn, Waiting, ZeedFields } from './new-tree-parts';
import { PairingSheet } from '../../phone/PairingSheet';
import { FreeTree } from './free-tree';
import { useInsets } from '../../../ui/insets';
import { holdText } from '../../../platform/held-text';

type Focus = React.RefObject<{ focus: () => void } | null>;

/** The launch of a journey, only in a build made with `EXPO_PUBLIC_E2E=1`; a normal build holds none of it. */
const useLaunch: (params: Record<string, string | undefined>, ctl: NewTreeController, done: () => void) => void =
  process.env.EXPO_PUBLIC_E2E === '1' ? (require('../../../e2e/tree') as typeof import('../../../e2e/tree')).useTreeLaunch : () => undefined;

function leave() {
  if (router.canGoBack()) router.back();
  else router.replace('/biblioteca');
}

/** What she reads before the first turn: the kind, the name and the kit's opening question. */
function Opening({ ctl }: { ctl: NewTreeController }) {
  const chosen = { kitId: ctl.draft?.details.kitId ?? '', form: ctl.draft?.details.form ?? '' };
  return (
    <>
      <Bubble>{words.kindAsk}</Bubble>
      {ctl.options || ctl.error ? <Kinds chips={formChips(ctl.options?.kits ?? [], chosen, ctl.locked)} onChoose={ctl.chooseForm} /> : <KindsGaps />}
      <NameField value={ctl.name} onChange={ctl.setName} />
      {ctl.kit?.ownLevels ? <FreeTree ctl={ctl} kit={ctl.kit} /> : null}
      {ctl.kit ? <Bubble testID="tree-opening">{ctl.kit.openingQuestion}</Bubble> : null}
    </>
  );
}

/** The line about the Mac when it cannot answer now, with the desktop's way on without AI. */
function Standing({ ctl, onConnect }: { ctl: NewTreeController; onConnect: () => void }) {
  const p = usePalette();
  const line = standingLine(ctl.standing);
  if (!line) return null;
  return (
    <View testID="tree-standing" style={{ marginTop: 4, marginBottom: 8 }}>
      <Text accessibilityLiveRegion="polite" style={{ fontSize: 14, lineHeight: 20, color: p.ink2 }}>{line}</Text>
      <View style={{ flexDirection: 'row', gap: 6, marginTop: 6 }}>
        <Btn small variant="secondary" label={es.newTree.manualAction} onPress={() => ctl.setManual(true)} disabled={!ctl.ready} testID="tree-manual" style={{ opacity: ctl.ready ? 1 : 0.4 }} />
        {ctl.standing === 'none' ? <Btn small variant="quiet" label={es.newTree.connect} onPress={onConnect} testID="tree-connect" /> : null}
      </View>
    </View>
  );
}

/** The conversation: the opening, each turn with its roots, what waits for the Mac and the turn being asked now. */
function Thread({ ctl, onConnect }: { ctl: NewTreeController; onConnect: () => void }) {
  const p = usePalette();
  const turns = ctl.draft ? threadTurns(ctl.draft, ctl.kit?.rootTypes ?? []) : [];
  return (
    <View testID="tree-thread">
      <Opening ctl={ctl} />
      {turns.map((turn, at) => (
        <Turn key={at} turn={turn} at={at} onDecide={ctl.decide} />
      ))}
      <Waiting items={ctl.waiting} onDiscard={ctl.discardWaiting} onRetry={ctl.retryWaiting} />
      {ctl.sending ? (
        <>
          <Bubble mine>{ctl.sending}</Bubble>
          <AnswerWait who={es.waits.mac} title={es.newTree.thinking} testID="tree-thinking" style={{ marginBottom: 8 }}>
            <Lines widths={['100%', '82%']} />
          </AnswerWait>
        </>
      ) : null}
      {ctl.error ? <Text testID="tree-error" accessibilityLiveRegion="polite" style={{ marginBottom: 8, fontSize: 14, color: p.warn }}>{ctl.error}</Text> : null}
      <Standing ctl={ctl} onConnect={onConnect} />
    </View>
  );
}

/** «Seguir sin IA»: the Semilla written by hand, as the desktop draws it when no AI is connected. */
function ManualSeed({ ctl, onCreate }: { ctl: NewTreeController; onCreate: Work }) {
  const p = usePalette();
  if (!ctl.draft) return null;
  return (
    <View testID="tree-manual-seed">
      <Opening ctl={ctl} />
      <Text style={{ marginBottom: 12, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{es.newTree.manual}</Text>
      <ZeedFields zeed={ctl.draft.zeed} fields={['premise', 'centralProblem']} changed={[]} onEdit={ctl.editZeed} />
      {ctl.error ? <Text testID="tree-error" style={{ marginBottom: 8, fontSize: 14, color: p.warn }}>{ctl.error}</Text> : null}
      <View style={{ flexDirection: 'row', gap: 8 }}>
        <WaitButton small label={es.newTree.create} doing={words.creating} work={onCreate} disabled={!ctl.ready} busy={ctl.saving} testID="tree-create" />
        <Btn small variant="secondary" label={es.newTree.next} onPress={() => ctl.setManual(false)} testID="tree-to-conversation" />
      </View>
    </View>
  );
}

/** The sheet's content: the Semilla to write and every root not discarded, to decide. */
function SeedAndRoots({ ctl }: { ctl: NewTreeController }) {
  const p = usePalette();
  if (!ctl.draft) return null;
  const roots = liveRoots(ctl.draft, ctl.kit?.rootTypes ?? []);
  return (
    <>
      <ZeedFields zeed={ctl.draft.zeed} changed={changedFields(ctl.draft, ctl.edited)} onEdit={ctl.editZeed} />
      {roots.length > 0 ? <Text style={{ marginTop: 8, marginBottom: 8, fontSize: 15, fontWeight: '600', color: p.ink }}>{es.newTree.roots}</Text> : null}
      {roots.map((card) => (
        <RootIdea key={card.index} card={card} onDecide={ctl.decide} />
      ))}
    </>
  );
}

/** The key the reply she is writing is held under while the screen is open. */
const TREE_REPLY = 'tree:reply';

function useScreen() {
  const params = useLocalSearchParams<Record<string, string>>();
  const ctl = useNewTree(typeof params.draft === 'string' ? params.draft : null);
  const { reload } = useSpace();
  const [sheet, setSheet] = useState(false);
  const [pairing, setPairing] = useState(false);
  const focus: Focus = useRef(null);
  const create = async (): Promise<Outcome> => {
    const { created, reason } = await ctl.create();
    if (!created) return reason === null ? undefined : { failed: reason };
    holdText(TREE_REPLY, '');
    leave();
    return undefined;
  };
  const cancel = () => {
    // What she had not sent yet goes with the screen, as it did when the field alone held it.
    holdText(TREE_REPLY, '');
    ctl.keep();
    reload();
    leave();
  };
  useLaunch(params, ctl, leave);
  useLaunchStep('free', () => ctl.chooseForm('free', 'together'), ctl.kit !== null);
  return { ctl, sheet, setSheet, pairing, setPairing, focus, create, cancel };
}

type Screen = ReturnType<typeof useScreen>;

function Sheets({ screen }: { screen: Screen }) {
  return (
    <>
      <SeedSheet visible={screen.sheet} onClose={() => screen.setSheet(false)}>
        <SeedAndRoots ctl={screen.ctl} />
      </SeedSheet>
      <PairingSheet visible={screen.pairing} onClose={() => screen.setPairing(false)} />
    </>
  );
}

function useEndScroll(ctl: NewTreeController) {
  const scroll = useRef<React.ComponentRef<typeof ScrollView>>(null);
  const size = (ctl.draft?.turns.length ?? 0) + ctl.waiting.length + (ctl.sending ? 1 : 0);
  useEffect(() => {
    if (size === 0) return undefined;
    const frame = requestAnimationFrame(() => scroll.current?.scrollToEnd({ animated: true }));
    return () => cancelAnimationFrame(frame);
  }, [size]);
  return scroll;
}

function PhoneNewTree({ screen }: { screen: Screen }) {
  const p = usePalette();
  const insets = useInsets();
  const { ctl } = screen;
  const scroll = useEndScroll(ctl);
  const start = ctl.draft ? summary(ctl.draft, ctl.kit, ctl.outline) : null;
  return (
    <View testID="new-tree" style={{ flex: 1, backgroundColor: p.window, paddingTop: insets.top }}>
      <View style={{ height: 44, flexDirection: 'row', alignItems: 'center', paddingHorizontal: 8 }}>
        <View style={{ flex: 1, alignItems: 'flex-start' }}>
          <Pressable testID="tree-cancel" accessibilityRole="button" accessibilityLabel={es.newTree.cancel} onPress={screen.cancel} style={{ minHeight: 44, justifyContent: 'center' }}>
            <Text maxFontSizeMultiplier={1.2} style={{ fontSize: 17, color: p.moss }}>{es.newTree.cancel}</Text>
          </Pressable>
        </View>
        <Text accessibilityRole="header" numberOfLines={1} maxFontSizeMultiplier={1.2} style={{ fontSize: 17, fontWeight: '600', color: p.ink }}>{es.newTree.title}</Text>
        <View style={{ flex: 1 }} />
      </View>
      <KeyboardAvoidingView behavior="padding" style={{ flex: 1 }}>
        <ScrollView ref={scroll} contentContainerStyle={{ paddingHorizontal: 16, paddingBottom: 16 }} keyboardShouldPersistTaps="handled">
          {ctl.manual ? <ManualSeed ctl={ctl} onCreate={screen.create} /> : <Thread ctl={ctl} onConnect={() => screen.setPairing(true)} />}
          {!ctl.manual && start && ctl.draft && hasZeed(ctl.draft) ? (
            <StartCard title={start.title} line={start.line} canCreate={ctl.ready} saving={ctl.saving} onCreate={screen.create} onTalk={() => screen.focus.current?.focus()} onOpen={() => screen.setSheet(true)} />
          ) : null}
        </ScrollView>
        {ctl.manual ? null : (
          <View style={{ flexDirection: 'row', alignItems: 'center', gap: 4, paddingTop: 6, paddingHorizontal: 10, paddingBottom: Math.max(insets.bottom - 4, 6), borderTopWidth: 1, borderTopColor: p.line, backgroundColor: p.panel }}>
            <View style={{ flex: 1 }}>
              <Composer onSend={ctl.send} disabled={!ctl.ready || ctl.sending !== null} focusRef={screen.focus} hold={TREE_REPLY} />
            </View>
          </View>
        )}
      </KeyboardAvoidingView>
      <Sheets screen={screen} />
    </View>
  );
}

/** The iPad's «Lo que va saliendo»: the name, the kind, the Semilla and the roots, and «Crear el árbol». */
function Side({ screen }: { screen: Screen }) {
  const { ctl } = screen;
  if (!ctl.draft) return null;
  const rows = sideRows(ctl.draft, ctl.kit, ctl.kit?.rootTypes ?? []);
  const canCreate = ctl.ready && (ctl.manual || hasZeed(ctl.draft));
  return (
    <View testID="tree-side" style={{ width: 300 }}>
      <Sec first>{words.side}</Sec>
      <Group>
        {rows.map((row) => (
          <Row
            key={row.key}
            icon={row.icon}
            title={row.title}
            detail={row.detail}
            testID={`tree-side-${row.key}`}
            onPress={row.key === 'zeed' || row.key === 'roots' ? () => screen.setSheet(true) : undefined}
          />
        ))}
      </Group>
      <View style={{ marginTop: 16 }}>
        <WaitButton wide label={es.newTree.create} doing={words.creating} work={screen.create} disabled={!canCreate} busy={ctl.saving} testID="tree-create-side" />
      </View>
    </View>
  );
}

function WideNewTree({ screen }: { screen: Screen }) {
  const p = usePalette();
  const insets = useInsets();
  const { ctl } = screen;
  const scroll = useEndScroll(ctl);
  return (
    <View testID="new-tree" style={{ flex: 1, backgroundColor: p.window, paddingTop: insets.top }}>
      <View style={{ height: 50, flexDirection: 'row', alignItems: 'center', gap: 4, paddingHorizontal: 12 }}>
        <Pressable testID="tree-cancel" accessibilityRole="button" accessibilityLabel={es.newTree.cancel} onPress={screen.cancel} style={{ minHeight: 44, paddingHorizontal: 8, justifyContent: 'center' }}>
          <Text maxFontSizeMultiplier={1.2} style={{ fontSize: 17, color: p.moss }}>{es.newTree.cancel}</Text>
        </Pressable>
        <View style={{ flex: 1 }} />
        <Text accessibilityRole="header" numberOfLines={1} maxFontSizeMultiplier={1.2} style={{ fontSize: 17, fontWeight: '600', color: p.ink }}>{es.newTree.title}</Text>
        <View style={{ flex: 1 }} />
        <View style={{ width: 80 }} />
      </View>
      {/* The keyboard's padding replaces any bottom padding of the avoiding view itself: the board's 24 points live inside it. */}
      <KeyboardAvoidingView behavior="padding" style={{ flex: 1 }}>
        <View style={{ flex: 1, flexDirection: 'row', gap: 28, paddingHorizontal: 28, paddingBottom: Math.max(insets.bottom, 24) }}>
          <View style={{ flex: 1, minWidth: 0 }}>
            <View style={{ flex: 1, maxWidth: 600 }}>
              <ScrollView ref={scroll} contentContainerStyle={{ paddingBottom: 12 }} keyboardShouldPersistTaps="handled">
                {ctl.manual ? <ManualSeed ctl={ctl} onCreate={screen.create} /> : <Thread ctl={ctl} onConnect={() => screen.setPairing(true)} />}
              </ScrollView>
              {ctl.manual ? null : <Composer onSend={ctl.send} disabled={!ctl.ready || ctl.sending !== null} focusRef={screen.focus} hold={TREE_REPLY} />}
            </View>
          </View>
          <Side screen={screen} />
        </View>
      </KeyboardAvoidingView>
      <Sheets screen={screen} />
    </View>
  );
}

export function NewTree() {
  const { width } = useWindowDimensions();
  // The conversation lives above the two layouts: a window that crosses the breakpoint draws the other one with the same conversation.
  const screen = useScreen();
  return shellFor(width) === 'sidebar' ? <WideNewTree screen={screen} /> : <PhoneNewTree screen={screen} />;
}
