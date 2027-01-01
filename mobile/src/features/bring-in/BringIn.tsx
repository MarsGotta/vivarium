// P4 «Añadir árbol» on the iPhone and the iPad (`design/mobile/iPhoneTraerArbol.dc.html`, `iPadTraerArbol.dc.html`): the folder
// she picked in Files and copied, «Lo que he encontrado», a group's items and the one button. The phone copies and reads the folder
// itself; the proposal, each decision, applying and undoing are the Mac's, and while the Mac is away the screen says so.
import type { GroupKind } from '@engine/bindings';
import { router, useLocalSearchParams } from 'expo-router';
import { useEffect, useRef, useState, type ReactNode } from 'react';
import { Pressable, ScrollView, Text, View, useWindowDimensions } from 'react-native';

import { useBringIn, type BringIn as State } from './use-bring-in';
import { groupOf, listsFound } from './bring-in';
import { bringIn as copy } from '../../copy/bring-in-copy';
import { shellFor } from '../../platform/layout';
import { usePalette } from '../../theme/palette';
import { Foot } from '../../ui/kit';
import { Action, FolderRow, Found, GroupItems, Lines, PlanRows, Questions, Report } from './bring-in-parts';
import { useInsets } from '../../ui/insets';

const GROUPS: readonly GroupKind[] = ['characters', 'relationships', 'secrets', 'branches', 'bible', 'graph', 'documents'];
const groupParam = (value: string | undefined): GroupKind | null => GROUPS.find((kind) => kind === value) ?? null;

/** Back where she came from: the library, which is where «Añadir árbol» is opened. */
function leave() {
  if (router.canGoBack()) router.back();
  else router.replace('/biblioteca');
}

/** `.vm-nav` of this board: «Cancelar» with no chevron, and the title in the middle. */
function PhoneNav({ back, onBack, title }: { back: string; onBack: () => void; title: string }) {
  const p = usePalette();
  return (
    <View style={{ height: 44, flexDirection: 'row', alignItems: 'center', paddingHorizontal: 8 }}>
      <View style={{ flex: 1, alignItems: 'flex-start' }}>
        <Pressable testID="bring-cancel" accessibilityRole="button" accessibilityLabel={back} onPress={onBack} style={{ minHeight: 44, justifyContent: 'center', maxWidth: 150 }}>
          <Text numberOfLines={1} style={{ fontSize: 17, color: p.moss }}>
            {back}
          </Text>
        </Pressable>
      </View>
      <Text accessibilityRole="header" numberOfLines={1} style={{ fontSize: 17, fontWeight: '600', color: p.ink, textAlign: 'center' }}>
        {title}
      </Text>
      <View style={{ flex: 1 }} />
    </View>
  );
}

/** `.vm-bar`: the button on the panel, a hairline above it. */
function PhoneBar({ children }: { children: ReactNode }) {
  const p = usePalette();
  const insets = useInsets();
  return (
    <View style={{ flexDirection: 'row', alignItems: 'center', gap: 4, paddingTop: 6, paddingHorizontal: 10, paddingBottom: Math.max(30, insets.bottom - 4), borderTopWidth: 1, borderTopColor: p.line, backgroundColor: p.panel }}>
      <View style={{ flex: 1 }}>{children}</View>
    </View>
  );
}

function PhoneFrame({ back, onBack, title, children, bar, testID }: { back: string; onBack: () => void; title: string; children: ReactNode; bar?: ReactNode; testID: string }) {
  const p = usePalette();
  const insets = useInsets();
  return (
    <View testID={testID} style={{ flex: 1, backgroundColor: p.window, paddingTop: insets.top }}>
      <PhoneNav back={back} onBack={onBack} title={title} />
      <ScrollView style={{ flex: 1 }} contentContainerStyle={{ paddingHorizontal: 16, paddingBottom: 16 }}>
        {children}
      </ScrollView>
      {bar ? <PhoneBar>{bar}</PhoneBar> : null}
    </View>
  );
}

function PhoneBringIn({ state, initial }: { state: State; initial: GroupKind | null }) {
  const [open, setOpen] = useState<GroupKind | null>(initial);
  const [plan, setPlan] = useState(false);
  const view = state.view;
  const group = view ? groupOf(view, open) : null;
  if (group) {
    return (
      <PhoneFrame testID="bring-in-group" back={copy.title} onBack={() => setOpen(null)} title={group.label}>
        <GroupItems state={state} group={group} wide={false} />
      </PhoneFrame>
    );
  }
  if (plan && view) {
    return (
      <PhoneFrame testID="bring-in-plan" back={copy.title} onBack={() => setPlan(false)} title={copy.seePlan}>
        <PlanRows view={view} />
      </PhoneFrame>
    );
  }
  const found = view && listsFound(state.standing) ? view : null;
  return (
    <PhoneFrame testID="bring-in" back={copy.cancel} onBack={leave} title={copy.title} bar={<Action state={state} />}>
      <FolderRow state={state} />
      {found ? <Found view={found} onOpen={setOpen} onPlan={found.groups.length === 0 ? () => setPlan(true) : undefined} /> : null}
      {found ? <Questions state={state} view={found} /> : null}
      {found ? <Foot>{copy.foot}</Foot> : null}
      {view && state.standing === 'done' ? <Report view={view} /> : null}
      <Lines state={state} device="iPhone" />
    </PhoneFrame>
  );
}

/** `.vt-bar` of this board: «Cancelar» in moss at 400, the title in the middle, and a spacer as wide as the board's. */
function WideBar() {
  const p = usePalette();
  return (
    <View style={{ height: 50, flexDirection: 'row', alignItems: 'center', gap: 4, paddingHorizontal: 12 }}>
      <Pressable testID="bring-cancel" accessibilityRole="button" accessibilityLabel={copy.cancel} onPress={leave} style={{ minHeight: 44, paddingHorizontal: 8, justifyContent: 'center' }}>
        <Text style={{ fontSize: 17, color: p.moss }}>{copy.cancel}</Text>
      </Pressable>
      <View style={{ flex: 1 }} />
      <Text accessibilityRole="header" numberOfLines={1} style={{ fontSize: 17, fontWeight: '600', color: p.ink }}>
        {copy.title}
      </Text>
      <View style={{ flex: 1 }} />
      <View style={{ width: 80 }} />
    </View>
  );
}

/** The right column: the chosen group's items, or, before the Mac proposed anything, the plan the phone read. */
function WideDetail({ state, selected }: { state: State; selected: GroupKind | null }) {
  const view = state.view;
  if (!view || !listsFound(state.standing)) return null;
  const group = groupOf(view, selected) ?? view.groups[0] ?? null;
  if (group) return <GroupItems state={state} group={group} wide />;
  return view.plan.length > 0 ? <PlanRows view={view} /> : null;
}

function WideBringIn({ state, initial }: { state: State; initial: GroupKind | null }) {
  const p = usePalette();
  const insets = useInsets();
  const view = state.view;
  const [selected, setSelected] = useState<GroupKind | null>(initial);
  const shown = view ? (groupOf(view, selected) ?? view.groups[0] ?? null) : null;
  const found = view && listsFound(state.standing) ? view : null;
  return (
    <View testID="bring-in" style={{ flex: 1, backgroundColor: p.window, paddingTop: insets.top }}>
      <WideBar />
      <ScrollView style={{ flex: 1 }} contentContainerStyle={{ paddingHorizontal: 28, paddingBottom: 24 }}>
        <View style={{ flexDirection: 'row', gap: 24 }}>
          <View style={{ width: 360 }}>
            <FolderRow state={state} />
            {found ? <Found view={found} current={shown?.kind ?? null} onOpen={setSelected} /> : null}
            {found ? <Questions state={state} view={found} /> : null}
            {view && state.standing === 'done' ? <Report view={view} /> : null}
            <View style={{ marginTop: 16 }}>
              <Action state={state} />
            </View>
            <Lines state={state} device="iPad" />
          </View>
          <View style={{ flex: 1, minWidth: 0 }}>
            <WideDetail state={state} selected={selected} />
          </View>
        </View>
      </ScrollView>
    </View>
  );
}

export function BringIn() {
  const { width } = useWindowDimensions();
  const params = useLocalSearchParams<{ folder?: string; group?: string; pick?: string }>();
  const wide = shellFor(width) === 'sidebar';
  const state = useBringIn(params.folder ?? null, wide ? 'iPad' : 'iPhone', params.pick !== undefined);
  const asked = useRef(false);
  // Nothing picked yet and nothing waiting: the picker opens by itself, once.
  const { standing, folder, settled, pick } = state;
  useEffect(() => {
    if (asked.current || !settled || standing !== 'pick' || folder) return;
    asked.current = true;
    pick();
  }, [standing, folder, settled, pick]);
  const initial = groupParam(params.group);
  return wide ? <WideBringIn state={state} initial={initial} /> : <PhoneBringIn state={state} initial={initial} />;
}
