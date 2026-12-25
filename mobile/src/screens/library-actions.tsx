// What a tree's «…» and its state open (`iPhoneBibliotecaEstado`, `EstadosArbol`): the states, its name, «Archivar» and «Eliminar…»,
// on a sheet on the iPhone and on a menu beside the card on the iPad.
import { useEffect, useRef, useState, type ComponentRef, type ReactNode } from 'react';
import { AccessibilityInfo, Pressable, Text, TextInput, View, findNodeHandle } from 'react-native';

import { es, fill } from '@ui/copy/es';
import { TREE_STATES, stateOf, treeHolds, treeLine } from '@ui/rules/library';
import type { LibraryOrder, TreeState } from '@engine/bindings';

import type { LibraryActions } from '../lib/use-library';
import { library } from '../model/copy';
import { stayedBecause } from '../model/library-client';
import type { WorkSummary } from '../model/payload';
import { useSync } from '../lib/use-sync';
import { usePalette } from '../theme/palette';
import { Icon } from '../ui/Icon';
import { Btn, IconButton, Sec, prose } from '../ui/kit';
import { Dialog, Menu, Sheet, type Spot } from '../ui/sheet';
import { StateGlyph } from '../ui/state-glyph';
import { WaitButton } from '../ui/waits';

/** What is open over the library. A menu has the spot she touched; a sheet has none. */
export type Open =
  | { readonly kind: 'tree'; readonly id: string }
  | { readonly kind: 'states'; readonly id: string; readonly at: Spot }
  | { readonly kind: 'more'; readonly id: string; readonly at: Spot }
  | { readonly kind: 'rename'; readonly id: string }
  | { readonly kind: 'remove'; readonly id: string }
  | { readonly kind: 'order'; readonly at: Spot };

/** A row of a menu or of a sheet, 44 points tall at the least. */
function Choice({ label, hint, lead, chosen, danger, onPress, first, testID }: { label: string; hint?: string; lead?: ReactNode; chosen?: boolean; danger?: boolean; onPress: () => void; first?: boolean; testID: string }) {
  const p = usePalette();
  return (
    <Pressable
      testID={testID}
      accessibilityRole={chosen === undefined ? 'button' : 'radio'}
      accessibilityState={{ checked: chosen }}
      accessibilityLabel={hint ? `${label}. ${hint}` : label}
      onPress={onPress}
      style={({ pressed }) => ({ minHeight: 44, flexDirection: 'row', alignItems: 'flex-start', gap: 12, paddingVertical: 11, paddingHorizontal: 14, borderTopWidth: first ? 0 : 1, borderTopColor: p.line, backgroundColor: pressed ? p.sunk : 'transparent' })}
    >
      {lead ? <View style={{ width: 18, paddingTop: 5 }}>{lead}</View> : null}
      <View style={{ flex: 1 }}>
        <Text style={{ fontSize: 17, lineHeight: 22, color: danger ? p.del : p.ink }}>{label}</Text>
        {hint ? <Text style={{ fontSize: 14, lineHeight: 19, color: p.ink3 }}>{hint}</Text> : null}
      </View>
      <View style={{ width: 18, paddingTop: 2 }}>{chosen ? <Icon name="check" size={18} color={p.moss} /> : null}</View>
    </Pressable>
  );
}

function States({ work, pick }: { work: WorkSummary; pick: (state: TreeState) => void }) {
  return (
    <View accessibilityRole="radiogroup" accessibilityLabel={es.library.stateOf}>
      {TREE_STATES.map((state, index) => (
        <Choice key={state} testID={`state-${state}`} first={index === 0} label={es.library.states[state].name} hint={es.library.states[state].hint} lead={<StateGlyph state={state} />} chosen={stateOf(work) === state} onPress={() => pick(state)} />
      ))}
    </View>
  );
}

function TreeSheet({ work, actions, show }: { work: WorkSummary; actions: LibraryActions; show: (open: Open | null) => void }) {
  const p = usePalette();
  const close = () => show(null);
  const group = { borderRadius: 12, backgroundColor: p.window, overflow: 'hidden' } as const;
  return (
    <Sheet onClose={close} testID="tree-sheet">
      <View style={{ flexDirection: 'row', alignItems: 'flex-start', gap: 8 }}>
        <View style={{ flex: 1 }}>
          <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{treeLine(work, false)}</Text>
          <Text accessibilityRole="header" style={{ fontSize: 19, lineHeight: 26, fontWeight: '600', color: p.ink }}>
            {work.title}
          </Text>
        </View>
        <IconButton name="x" label={es.library.add.close} color={p.ink2} onPress={close} testID="tree-sheet-x" />
      </View>
      <Sec>{library.stateHeading}</Sec>
      <View style={group}>
        <States
          work={work}
          pick={(state) => {
            close();
            actions.setState(work, state);
          }}
        />
      </View>
      <View style={[group, { marginTop: 14 }]}>
        <Choice testID="tree-rename" first label={es.library.rename} onPress={() => show({ kind: 'rename', id: work.id })} />
        <Choice
          testID="tree-archive"
          label={es.library.archive}
          onPress={() => {
            close();
            actions.archive(work);
          }}
        />
        <Choice testID="tree-remove" danger label={es.library.remove} onPress={() => show({ kind: 'remove', id: work.id })} />
      </View>
    </Sheet>
  );
}

function MoreMenu({ work, at, actions, show, open }: { work: WorkSummary; at: Spot; actions: LibraryActions; show: (open: Open | null) => void; open: (id: string) => void }) {
  return (
    <Menu at={at} onClose={() => show(null)} testID="tree-menu">
      <Choice
        testID="tree-open"
        first
        label={es.library.openTree}
        onPress={() => {
          show(null);
          open(work.id);
        }}
      />
      <Choice testID="tree-rename" label={es.library.rename} onPress={() => show({ kind: 'rename', id: work.id })} />
      <Choice
        testID="tree-archive"
        label={es.library.archive}
        onPress={() => {
          show(null);
          actions.archive(work);
        }}
      />
      <Choice testID="tree-remove" danger label={es.library.remove} onPress={() => show({ kind: 'remove', id: work.id })} />
    </Menu>
  );
}

function Rename({ work, actions, close }: { work: WorkSummary; actions: LibraryActions; close: () => void }) {
  const p = usePalette();
  const [name, setName] = useState(work.title);
  const [why, setWhy] = useState<string | null>(null);
  const save = () => {
    const failed = actions.rename(work, name);
    if (failed === null) return close();
    setWhy(failed);
  };
  return (
    <Dialog onClose={close} testID="rename-dialog">
      <Text accessibilityRole="header" style={{ marginBottom: 10, fontSize: 17, fontWeight: '600', color: p.ink }}>
        {es.library.rename}
      </Text>
      <TextInput
        testID="rename-field"
        accessibilityLabel={es.library.nameOf}
        value={name}
        onChangeText={setName}
        onSubmitEditing={save}
        autoFocus
        returnKeyType="done"
        style={[prose(), { minHeight: 44, paddingHorizontal: 12, borderRadius: 8, borderWidth: 1, borderColor: p.line2, fontSize: 19, color: p.ink }]}
      />
      {why ? (
        <Text accessibilityRole="alert" style={{ marginTop: 6, fontSize: 13, lineHeight: 18, color: p.ink }}>
          {why}
        </Text>
      ) : null}
      <View style={{ flexDirection: 'row', justifyContent: 'flex-end', gap: 8, marginTop: 14 }}>
        <Btn small variant="quiet" label={es.bringIn.cancel} onPress={close} testID="rename-cancel" />
        <Btn small label={es.bringIn.save} onPress={save} testID="rename-save" />
      </View>
    </Dialog>
  );
}

/** «¿Eliminar «…»?», or why the tree is still in its place. The focus starts on «Cancelar». */
function Removal({ work, actions, close }: { work: WorkSummary; actions: LibraryActions; close: () => void }) {
  const p = usePalette();
  const copy = es.library.removal;
  const { state } = useSync();
  const [stayed, setStayed] = useState<string | null>(null);
  const cancel = useRef<ComponentRef<typeof View>>(null);
  useEffect(() => {
    const node = cancel.current ? findNodeHandle(cancel.current) : null;
    if (node) AccessibilityInfo.setAccessibilityFocus?.(node);
  }, []);
  const remove = async () => {
    const reason = await actions.trash(work);
    if (reason === null) close();
    else setStayed(stayedBecause(reason, state.conflicts.length));
    return undefined;
  };
  const title = fill(stayed === null ? copy.title : copy.stayed, { title: work.title });
  return (
    <Dialog onClose={close} testID="removal-dialog">
      <Text accessibilityRole="header" style={{ fontSize: 17, lineHeight: 22, fontWeight: '600', color: p.ink }}>
        {title}
      </Text>
      <Text testID="removal-body" accessibilityLiveRegion="polite" style={{ marginTop: 6, fontSize: 15, lineHeight: 21, color: p.ink2 }}>
        {stayed ?? fill(copy.body, { holds: treeHolds(work) })}
      </Text>
      {stayed === null && !work.archived ? <Text style={{ marginTop: 6, fontSize: 13, lineHeight: 18, color: p.ink3 }}>{copy.rather}</Text> : null}
      <View style={{ flexDirection: 'row', flexWrap: 'wrap', justifyContent: 'flex-end', alignItems: 'flex-start', gap: 8, marginTop: 14 }}>
        {stayed === null && !work.archived ? (
          <Btn
            small
            variant="quiet"
            label={es.library.archive}
            testID="removal-archive"
            style={{ marginRight: 'auto' }}
            onPress={() => {
              close();
              actions.archive(work);
            }}
          />
        ) : null}
        <View ref={cancel} accessible={false}>
          <Btn small variant="secondary" label={copy.cancel} onPress={close} testID="removal-cancel" />
        </View>
        <WaitButton small variant={stayed === null ? 'danger' : 'secondary'} label={stayed === null ? copy.confirm : copy.retry} doing={copy.going} work={remove} testID="removal-confirm" />
      </View>
    </Dialog>
  );
}

function OrderMenu({ at, order, pick, close }: { at: Spot; order: LibraryOrder; pick: (order: LibraryOrder) => void; close: () => void }) {
  return (
    <Menu at={at} wide={200} onClose={close} testID="order-menu">
      {(['recent', 'state', 'name'] as const).map((each, index) => (
        <Choice
          key={each}
          testID={`order-${each}`}
          first={index === 0}
          label={es.library.orders[each]}
          chosen={order === each}
          onPress={() => {
            pick(each);
            close();
          }}
        />
      ))}
    </Menu>
  );
}

/** Whatever is open over the library, or nothing. */
export function LibraryOverlay({ open, show, works, actions, openTree }: { open: Open | null; show: (open: Open | null) => void; works: readonly WorkSummary[]; actions: LibraryActions; openTree: (id: string) => void }) {
  const close = () => show(null);
  if (!open) return null;
  if (open.kind === 'order') return <OrderMenu at={open.at} order={actions.order} pick={actions.setOrder} close={close} />;
  const work = works.find((each) => each.id === open.id);
  if (!work) return null;
  if (open.kind === 'tree') return <TreeSheet work={work} actions={actions} show={show} />;
  if (open.kind === 'more') return <MoreMenu work={work} at={open.at} actions={actions} show={show} open={openTree} />;
  if (open.kind === 'rename') return <Rename work={work} actions={actions} close={close} />;
  if (open.kind === 'remove') return <Removal work={work} actions={actions} close={close} />;
  return (
    <Menu at={open.at} wide={290} onClose={close} testID="state-menu">
      <States
        work={work}
        pick={(state) => {
          close();
          actions.setState(work, state);
        }}
      />
    </Menu>
  );
}
