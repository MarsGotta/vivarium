// The pieces of «Añadir árbol» (P4) the iPhone and the iPad share: the folder row, the rows of «Lo que he encontrado», a group's
// items with the exact text proposed, the files in question, the plan, the lines under the list and the button. What they draw is
// the Mac's `Migration` (or, while the Mac is away, the phone's own reading of the folder); each step goes to the Mac.
import type { GroupKind, Migration, MigrationConflict, MigrationGroup, UnreadableFile } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';
import { useState } from 'react';
import { ActionSheetIOS, Alert, Pressable, ScrollView, Text, View } from 'react-native';

import type { BringIn } from './use-bring-in';
import type { Work } from '../../platform/use-wait';
import {
  applyingLine,
  askLine,
  bringLabel,
  canBring,
  conflictRow,
  copyingLine,
  fileOptions,
  foundRows,
  groupNotes,
  groupSource,
  groupTitle,
  itemRow,
  kindNames,
  reportRows,
  reportTitle,
  stoppedLine,
  unreadableRow,
  type FoundRow,
  type ItemRow,
} from './bring-in';
import { bringIn as copy } from '../../copy/bring-in-copy';
import type { Device } from '../../copy/copy';
import { usePalette } from '../../theme/palette';
import { Icon } from '../../ui/Icon';
import './bring-in-icons';
import { Btn, Foot, Group, Row, Sec } from '../../ui/kit';
import { AppModal } from '../../ui/modal';
import { useInsets } from '../../ui/insets';
import { AnswerWait, WaitButton } from '../../ui/waits';

const desk = es.bringIn;

/** A sheet of choices, the system's own; `choose` gets the index she pressed. */
function sheet(title: string, options: readonly string[], choose: (index: number) => void): void {
  ActionSheetIOS.showActionSheetWithOptions({ title, options: [...options, copy.sheet.cancel], cancelButtonIndex: options.length }, (index) => {
    if (index < options.length) choose(index);
  });
}

/** The 24 point ring before a row of «Lo que he encontrado»: moss with a check when accepted, an empty ring when not. */
export function Ring({ mark }: { mark: FoundRow['mark'] }) {
  const p = usePalette();
  if (mark === null) return null;
  const accepted = mark === 'accepted';
  return (
    <View
      testID={accepted ? 'ring-accepted' : 'ring-open'}
      style={{
        width: 24,
        height: 24,
        borderRadius: 12,
        alignItems: 'center',
        justifyContent: 'center',
        backgroundColor: accepted ? p.moss : 'transparent',
        borderWidth: accepted ? 0 : 2,
        borderColor: p.line2,
      }}
    >
      {accepted ? <Icon name="check" size={15} color={p.onAccent} /> : null}
    </View>
  );
}

/** The picked folder, as Files names it, and «Cambiar», which opens the picker again. */
export function FolderRow({ state }: { state: BringIn }) {
  const busy = state.standing === 'copying' || state.standing === 'applying';
  return (
    <Group>
      <Row icon="folder" title={state.from || copy.choose} meta={state.folder ? copy.change : undefined} onPress={busy ? undefined : state.pick} testID="bring-folder" />
    </Group>
  );
}

/** «Lo que he encontrado»: the groups the Mac proposed, or the inventory the phone read. */
export function Found({ view, current, onOpen, onPlan }: { view: Migration; current?: GroupKind | null; onOpen: (kind: GroupKind) => void; onPlan?: () => void }) {
  const p = usePalette();
  const rows = foundRows(view);
  return (
    <>
      <Sec more={onPlan && view.plan.length > 0 ? copy.seePlan : undefined} onMore={onPlan} testID="bring-plan">
        {copy.found}
      </Sec>
      <Group testID="bring-found">
        {rows.map((row) => (
          <Row
            key={row.key}
            testID={`found-${row.key}`}
            leading={
              <>
                <Ring mark={row.mark} />
                <Icon name={row.icon} size={20} color={p.ink3} />
              </>
            }
            title={row.title}
            detail={row.detail}
            current={row.group !== null && row.group === current}
            chevron={row.group ? 'right' : undefined}
            onPress={row.group ? () => onOpen(row.group as GroupKind) : undefined}
          />
        ))}
      </Group>
    </>
  );
}

/** What she may change of one item: what it becomes, the day it was published, its name. Each goes to the Mac. */
function changeItem(state: BringIn, item: ItemRow): void {
  const folder = state.folder;
  if (!folder || !state.mac) return;
  const names = kindNames(item.kinds);
  const options = [...names, ...(item.dated ? [copy.sheet.publishedOn] : []), copy.sheet.correct];
  sheet(item.name, options, (index) => {
    const kind = item.kinds[index];
    if (kind) return state.change({ type: 'kind', folder, id: item.id, kind });
    if (item.dated && index === names.length) {
      Alert.prompt(desk.publishedOn, desk.publishedHint, (day) => state.change({ type: 'published', folder, id: item.id, day }), 'plain-text', item.published ?? '');
      return undefined;
    }
    Alert.prompt(desk.correct, undefined, (name) => {
      if (name.trim()) state.change({ type: 'correct', folder, id: item.id, name: name.trim(), label: item.label });
    }, 'plain-text', item.name);
    return undefined;
  });
}

/** Every line an item says, word for word: «De la biblia: «…»». */
const linesOf = (item: ItemRow): string | undefined => item.lines.map((line) => `${line.label}: ${line.text}`).join('\n') || undefined;

/** One item on the iPhone: its name, what it becomes on the right, and below it every line it says, with its exact text. */
function Item({ item, onPress, separator }: { item: ItemRow; onPress?: () => void; separator?: number }) {
  return <Row testID={`item-${item.id}`} title={item.name} detail={linesOf(item)} meta={item.meta} onPress={onPress} separator={separator} />;
}

/** One item on the iPad, as its board draws it: the file's glyph, its name at 15 points and what it becomes; then its lines. */
function WideItem({ item, onPress, separator }: { item: ItemRow; onPress?: () => void; separator?: number }) {
  const p = usePalette();
  const lines = linesOf(item);
  return (
    <Pressable
      testID={`item-${item.id}`}
      accessibilityRole={onPress ? 'button' : undefined}
      accessibilityLabel={[item.name, item.meta, lines].filter(Boolean).join(', ')}
      disabled={!onPress}
      onPress={onPress}
      style={({ pressed }) => ({ minHeight: 44, paddingVertical: 10, paddingHorizontal: 16, flexDirection: 'row', alignItems: 'center', gap: 12, backgroundColor: pressed ? p.sunk : 'transparent' })}
    >
      {separator !== undefined ? <View style={{ position: 'absolute', top: 0, left: separator, right: 0, height: 1, backgroundColor: p.line }} /> : null}
      <Icon name="file-text" size={18} color={p.ink3} />
      <View style={{ flexShrink: 1, flexGrow: 1 }}>
        <Text style={{ fontSize: 15, lineHeight: 22, color: p.ink }}>{item.name}</Text>
        {lines ? <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{lines}</Text> : null}
      </View>
      <Text style={{ fontSize: 15, color: p.ink3 }}>{item.meta}</Text>
    </Pressable>
  );
}

/** The work's name, which the branches' group lets her correct. */
function WorkTitle({ state, view }: { state: BringIn; view: Migration }) {
  const folder = state.folder;
  const rename = () =>
    Alert.prompt(copy.sheet.title, desk.workNameHint, (title) => folder && state.change({ type: 'title', folder, title: title.trim() }), 'plain-text', view.title);
  return (
    <Group style={{ marginTop: 12 }}>
      <Row icon="feather" title={view.title} detail={desk.workName} meta={desk.correct} onPress={state.mac && folder ? rename : undefined} testID="bring-work-title" />
    </Group>
  );
}

/** A group's items, with what the AI or the bible says of each word for word, and the two decisions on the group. */
export function GroupItems({ state, group, wide }: { state: BringIn; group: MigrationGroup; wide: boolean }) {
  const folder = state.folder;
  const here = state.mac !== null && folder !== null && !state.busy;
  const decide = (decision: 'accepted' | 'discarded') => (folder ? state.step({ type: 'group', folder, kind: group.kind, decision }) : undefined);
  const view = state.view;
  return (
    <>
      <Sec first={wide}>{groupTitle(group)}</Sec>
      <Group testID={`group-${group.kind}`}>
        {group.items.map((item) => {
          const row = itemRow(item);
          const change = here ? () => changeItem(state, row) : undefined;
          return wide ? <WideItem key={item.id} item={row} onPress={change} /> : <Item key={item.id} item={row} onPress={change} />;
        })}
      </Group>
      <Foot>{wide ? copy.detailFoot : groupSource(group)}</Foot>
      {groupNotes(group).map((note) => (
        <Foot key={note}>{`${desk.draftHeading}. ${note}`}</Foot>
      ))}
      {group.kind === 'branches' && view ? <WorkTitle state={state} view={view} /> : null}
      <View style={{ flexDirection: 'row', justifyContent: wide ? 'flex-end' : 'space-between', gap: 10, marginTop: 16 }}>
        <WaitButton small variant="secondary" label={desk.discard} doing={desk.discard} disabled={!here} work={() => decide('discarded')} testID="group-discard" />
        <WaitButton small label={desk.accept} doing={desk.accept} disabled={!here} work={() => decide('accepted')} testID="group-accept" />
      </View>
    </>
  );
}

function decideFile(state: BringIn, file: UnreadableFile): void {
  const folder = state.folder;
  if (!folder) return;
  const options = fileOptions(file);
  sheet(file.path, options.map((option) => option.label), (index) => {
    const option = options[index];
    if (option) state.change({ type: 'file', folder, path: file.path, decision: option.decision });
  });
}

function decideConflict(state: BringIn, conflict: MigrationConflict, show: (path: string) => void): void {
  const folder = state.folder;
  if (!folder) return;
  const options = [desk.conflict.see, desk.conflict.keep, desk.conflict.use, ...(conflict.choice ? [desk.unreadable.change] : [])];
  const choices = [null, 'keep', 'useBible', null] as const;
  sheet(conflictRow(conflict).title, options, (index) => {
    if (index === 0) return show(conflict.path);
    state.change({ type: 'conflict', folder, path: conflict.path, choice: choices[index] ?? null });
    return undefined;
  });
}

/** The two versions of a file in the way, side by side as the Mac sends them. */
function BothVersions({ texts, onClose }: { texts: { current: string; incoming: string } | null; onClose: () => void }) {
  const p = usePalette();
  const insets = useInsets();
  return (
    <AppModal visible={texts !== null} animationType="slide" presentationStyle="pageSheet" onRequestClose={onClose}>
      <View style={{ flex: 1, backgroundColor: p.window, paddingTop: 12, paddingBottom: insets.bottom }}>
        <View style={{ flexDirection: 'row', alignItems: 'center', paddingHorizontal: 16, minHeight: 44 }}>
          <Text style={{ flex: 1, fontSize: 17, fontWeight: '600', color: p.ink }}>{copy.both.title}</Text>
          <Btn small variant="quiet" label={copy.both.close} onPress={onClose} />
        </View>
        <ScrollView contentContainerStyle={{ paddingHorizontal: 16, paddingBottom: 24 }}>
          <Sec>{desk.conflict.current}</Sec>
          <Text style={{ fontSize: 15, lineHeight: 22, color: p.ink }}>{texts?.current}</Text>
          <Sec>{desk.conflict.incoming}</Sec>
          <Text style={{ fontSize: 15, lineHeight: 22, color: p.ink }}>{texts?.incoming}</Text>
        </ScrollView>
      </View>
    </AppModal>
  );
}

/** The files that cannot be read and those already in the tree, each with what she decided; deciding needs the Mac. */
export function Questions({ state, view }: { state: BringIn; view: Migration }) {
  const [both, setBoth] = useState<{ current: string; incoming: string } | null>(null);
  const here = state.mac !== null && !state.busy;
  if (view.unreadable.length === 0 && view.conflicts.length === 0) return null;
  const show = (path: string) => void state.texts(path).then((texts) => setBoth(texts));
  return (
    <>
      <Sec>{desk.unreadable.heading}</Sec>
      <Group testID="bring-questions">
        {view.unreadable.map((file) => {
          const row = unreadableRow(file);
          return <Row key={row.key} icon="file-text" title={row.title} detail={row.detail} warn={!row.settled} dimmed={!here} onPress={here ? () => decideFile(state, file) : undefined} />;
        })}
        {view.conflicts.map((conflict) => {
          const row = conflictRow(conflict);
          return <Row key={row.key} icon="file-text" title={row.title} detail={row.detail} warn={!row.settled} dimmed={!here} onPress={here ? () => decideConflict(state, conflict, show) : undefined} />;
        })}
      </Group>
      <BothVersions texts={both} onClose={() => setBoth(null)} />
    </>
  );
}

/** The final report once the Mac converted the folder: what it made and what needs her hand. */
export function Report({ view }: { view: Migration }) {
  return (
    <>
      <Sec>{reportTitle(view)}</Sec>
      <Group testID="bring-report">
        {reportRows(view).map((row) => (
          <Row key={row.key} title={row.title} meta={row.meta} />
        ))}
      </Group>
    </>
  );
}

/** What becomes what, the desktop's plan of the folder: what the phone reads itself, before any proposal. */
export function PlanRows({ view }: { view: Migration }) {
  return (
    <>
      <Sec first>{desk.planTitle}</Sec>
      <Group testID="bring-plan-rows">
        {view.plan.map((row) => (
          <Row key={row.from} title={row.from} detail={`${row.to} · ${row.detail}`} meta={desk.how[row.how]} />
        ))}
      </Group>
      <Foot>{desk.archivedNote}</Foot>
    </>
  );
}

/** What is under way now: the copy of the folder, the reading of it by the AI or its conversion, each with what is known for real. */
function UnderWay({ state }: { state: BringIn }) {
  const { standing, view, copying } = state;
  const inset = { marginHorizontal: 16 };
  if (standing === 'copying') {
    const count = copying && copying.total > 0 ? { value: copying.done, max: copying.total, label: copyingLine(copying) } : undefined;
    return <AnswerWait who={es.waits.files} title={copyingLine(copying)} count={count} beat={copying?.done} testID="bring-copying" style={inset} />;
  }
  // The Mac says how it goes every few seconds: each answer is a sign of life.
  if (standing === 'asking') return <AnswerWait who={es.waits.mac} title={desk.asking} beat={state.mac} testID="bring-asking" style={inset} />;
  if (standing !== 'applying' || !view) return null;
  const line = applyingLine(view);
  return (
    <AnswerWait
      who={es.waits.mac}
      title={desk.applyingTitle}
      detail={[view.current, line.count].filter(Boolean).join(' · ')}
      count={{ value: view.done, max: Math.max(view.total, 1), label: line.count }}
      beat={state.mac}
      testID="bring-applying"
      style={inset}
    />
  );
}

/** The quiet lines under the list: how the copy goes, where the Mac stands, what the AI is doing, how the conversion ends. */
export function Lines({ state, device }: { state: BringIn; device: Device }) {
  const p = usePalette();
  const view = state.view;
  const waiting = state.standing === 'waiting';
  const lines: string[] = [];
  if (waiting) lines.push(copy.waiting, fill(copy.waitingLine, { device }));
  const asked = state.mac && !state.mac.asking.running ? askLine(state.mac.asking) : null;
  if (asked) lines.push(asked);
  if (view && state.standing === 'interrupted') lines.push(desk.stoppedTitle, stoppedLine(view));
  if (state.notice) lines.push(state.notice);
  return (
    <View testID="bring-lines" style={{ marginTop: 10, gap: 4 }}>
      {lines.map((line, at) => (
        <Text key={`${at}-${line}`} style={{ marginHorizontal: 16, fontSize: at === 0 && waiting ? 15 : 13, lineHeight: 18, color: at === 0 && waiting ? p.ink2 : p.ink3 }}>
          {line}
        </Text>
      ))}
      <UnderWay key={state.standing} state={state} />
    </View>
  );
}

/** The one button the board draws at the foot, as each stage needs it; what needs the Mac is drawn disabled while it is away. */
export function Action({ state }: { state: BringIn }) {
  const { view, busy } = state;
  const bring = view ? bringLabel(view) : copy.copying;
  switch (state.standing) {
    case 'pick':
      return <Btn wide label={copy.choose} onPress={state.pick} testID="bring-action" />;
    case 'copying':
      return <WaitButton key="copy" wide busy label={bring} doing={copy.copying} work={nothing} testID="bring-action" />;
    case 'waiting':
      return <WaitButton key="wait" wide disabled label={view && view.groups.length > 0 ? bring : desk.askProposal} doing={desk.askProposal} work={nothing} testID="bring-action" />;
    case 'ready':
    case 'asking':
      return <WaitButton key="ask" wide label={desk.askProposal} doing={desk.asking} work={state.propose} busy={busy || state.standing === 'asking'} testID="bring-action" />;
    case 'proposal':
    case 'applying':
      return <WaitButton key="apply" wide label={bring} doing={desk.applyingTitle} work={state.apply} disabled={!view || !canBring(view)} busy={state.standing === 'applying'} testID="bring-action" />;
    case 'interrupted':
      return <Pair key="resume" first={desk.resume} onFirst={state.apply} state={state} />;
    case 'done':
      return <Pair key="open" first={desk.openTree} onFirst={state.openTree} state={state} />;
  }
}

/** The button of a stage where there is nothing to press: the copy is under way, or the Mac is away. */
const nothing = () => undefined;

function Pair({ first, onFirst, state }: { first: string; onFirst: Work; state: BringIn }) {
  return (
    <View style={{ alignSelf: 'stretch', gap: 6 }}>
      <WaitButton wide label={first} doing={first} work={onFirst} disabled={state.busy} testID="bring-action" />
      <WaitButton wide variant="quiet" label={desk.undo} doing={desk.undo} work={state.undo} disabled={state.busy} testID="bring-undo" />
    </View>
  );
}
