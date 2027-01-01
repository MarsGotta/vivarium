// «Desde cuándo»: since always or from a branch that holds text. It opens as a step of the sheet she is in: the parts of the chapter
// she has open, and the way to the rest. A branch chosen for another value asks first.
import { es, fill } from '@ui/copy/es';
import { branchChoices, referenceTo, sinceOf } from '@ui/rules/roots/properties';
import { sinceLabel } from '@ui/rules/roots/root-page';
import type { BranchNode, PropertyValueView } from '@engine/bindings';
import { createContext, type ReactNode, useContext, useState } from 'react';
import { Pressable, Text, View } from 'react-native';

import { useLaunchStep } from '../../../platform/launch-step';
import { useSpace } from '../../../space/space-context';
import { rootPageWords as words } from '../../../copy/copy';
import { rootChatPart } from '../../../space/stored-talk';
import { anotherPart } from '../../../space/words';
import { usePalette } from '../../../theme/palette';
import { Icon } from '../../../ui/Icon';
import { Btn, Group, Row, Sec } from '../../../ui/kit';
import type { OpenRoot } from './use-root';

/** What «Desde cuándo» is asked about: the value's since, as written, and what to do with the one she touches. */
export interface SinceAsk {
  readonly value: PropertyValueView;
  readonly choose: (since: string | null) => void;
}

/** The sheet that holds the value shows the choices as a step of its own. */
export const AskSince = createContext<(asked: SinceAsk) => void>(() => undefined);

export function SinceRow({ open, value, choose, testID, after }: { open: OpenRoot; value: PropertyValueView; choose: (since: string | null) => void; testID: string; after?: ReactNode }) {
  const p = usePalette();
  const ask = useContext(AskSince);
  const at = sinceOf(open.root, value.since, open.nodes, value.branch);
  useLaunchStep('since', (name) => (name === testID ? ask({ value, choose }) : undefined));
  return (
    <View style={{ flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', gap: 8 }}>
      <Pressable
        testID={testID}
        accessibilityRole="button"
        accessibilityLabel={`${es.rootPage.since.whenFrom}: ${sinceLabel(at)}`}
        onPress={() => ask({ value, choose })}
        hitSlop={{ top: 6, bottom: 6 }}
        style={{ flexDirection: 'row', alignItems: 'center', gap: 6, minHeight: 32, paddingHorizontal: 12, borderRadius: 16, borderWidth: 1, borderColor: p.line }}
      >
        <Text style={{ fontSize: 14, color: p.ink }}>{sinceLabel(at)}</Text>
        <Icon name="chevron-down" size={14} color={p.ink3} />
      </Pressable>
      {at.kind === 'branch' && at.draft ? <Text style={{ fontSize: 13, color: p.ink3 }}>{es.rootPage.since.draft}</Text> : null}
      {after ? <View style={{ marginLeft: 'auto' }}>{after}</View> : null}
    </View>
  );
}

/** The parts of the chapter she has open, or of the last one, under the name of what holds that chapter. */
function nearParts(nodes: readonly BranchNode[], openPart: string | null): { heading: string | null; parts: BranchNode[] } {
  const all = branchChoices(nodes, openPart);
  const anchor = all[0];
  const byId = new Map(nodes.map((node) => [node.id, node] as const));
  const parent = anchor?.parentId ? byId.get(anchor.parentId) : undefined;
  const above = parent?.parentId ? byId.get(parent.parentId) : undefined;
  const parts = branchChoices(nodes, null).filter((node) => node.parentId === anchor?.parentId);
  return { heading: (above ?? parent)?.short ?? null, parts };
}

/** The choices, with the one that holds marked. */
export function SinceChoices({ open, asked, done }: { open: OpenRoot; asked: SinceAsk; done: () => void }) {
  const p = usePalette();
  const { reading, current } = useSpace();
  const [all, setAll] = useState(false);
  const openPart = rootChatPart(current ? reading?.resumes[current.id] : null);
  const at = sinceOf(open.root, asked.value.since, open.nodes, asked.value.branch);
  const near = nearParts(open.nodes, openPart);
  const rest = branchChoices(open.nodes, null).filter((node) => !near.parts.includes(node));
  const pick = (since: string | null) => {
    done();
    asked.choose(since);
  };
  const chosen = (node: BranchNode) => at.kind === 'branch' && at.node.id === node.id;
  const row = (node: BranchNode) => {
    const notes = [node.firm ? null : es.rootPage.since.draft, node.id === openPart ? words.openNow : null].filter(Boolean).join(' · ');
    return <Row key={node.id} leading={<Radio on={chosen(node)} />} title={node.code} detail={notes || undefined} onPress={() => pick(referenceTo(open.root, node.id))} testID={`since-to-${node.id}`} />;
  };
  return (
    <View testID="since-choices" style={{ marginTop: 6 }}>
      <Group>
        <Row leading={<Radio on={asked.value.since === null} />} title={es.rootPage.since.always} onPress={() => pick(null)} testID="since-to-always" />
      </Group>
      {near.heading ? <Sec>{near.heading}</Sec> : <View style={{ height: 12 }} />}
      <Group>{near.parts.map(row)}</Group>
      {rest.length ? (
        <Group style={{ marginTop: 12, backgroundColor: p.raised }}>
          {/* What holds is always seen marked, also when it is in another part of the tree. */}
          {all ? rest.map(row) : rest.filter(chosen).map(row)}
          {all ? null : <Row title={anotherPart(wordsOf(near.parts[0]))} chevron="right" onPress={() => setAll(true)} testID="since-to-more" />}
        </Group>
      ) : null}
    </View>
  );
}

const wordsOf = (node: BranchNode | undefined) => ({ noun: node?.level.noun ?? '', plural: node?.level.plural ?? '', gender: node?.level.gender ?? ('feminine' as const) });

/** The round mark of a choice. */
function Radio({ on }: { on: boolean }) {
  const p = usePalette();
  return (
    <View testID={on ? 'radio-on' : 'radio-off'} style={{ width: 20, height: 20, borderRadius: 10, borderWidth: on ? 6 : 1.5, borderColor: on ? p.moss : p.line2 }} />
  );
}

/** «… ya cambia en X»: the branch she picked has another value. */
export function SinceClash({ property, where, now, change, carry }: { property: string; where: string; now: string; change: () => void; carry: () => void }) {
  const p = usePalette();
  return (
    <View testID="since-clash" style={{ marginTop: 8, gap: 6 }}>
      <Text style={{ fontSize: 15, fontWeight: '600', color: p.ink }}>{fill(es.rootPage.since.alreadyTitle, { property, where })}</Text>
      <Text style={{ fontSize: 14, color: p.ink3 }}>{fill(es.rootPage.since.alreadyNow, { value: now })}</Text>
      <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 8 }}>
        <Btn small variant="secondary" label={es.rootPage.since.changeThat} onPress={change} testID="clash-change" />
        <Btn small variant="quiet" label={es.rootPage.since.cancel} onPress={carry} testID="clash-cancel" />
      </View>
    </View>
  );
}
