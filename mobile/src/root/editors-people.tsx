// «Quién lo sabe»: only the people she puts, each with what they know and since when. And a text for each root she chooses, in a
// relationship the two it joins.
import { es, fill } from '@ui/copy/es';
import { referenceTo, sameName } from '@ui/rules/properties';
import { boxesOf, knowersOf, lastPart, type Knower } from '@ui/rules/root-page';
import type { PropertyValueView, PropertyView } from '@engine/bindings';
import { useState } from 'react';
import { Text, View } from 'react-native';

import { usePalette } from '../theme/palette';
import { SavedText } from '../ui/field';
import { Btn, Group, Row } from '../ui/kit';
import { Seg } from '../ui/roots-kit';
import { SwipeRow } from '../ui/swipe-row';
import { rootPageWords as phone } from '../model/copy';
import { RootChooser } from './editors-linked';
import { SinceRow } from './since';
import type { OpenRoot } from './use-root';

const STATES = ['not-yet', 'suspects', 'knows'] as const;
const READER = 'reader';

const emptyOf = (fields: Partial<PropertyValueView>): PropertyValueView => ({ words: [], since: null, source: null, of: null, who: null, ...fields });

/** Who can know a secret: the people of the work, and whoever reads. */
function candidates(open: OpenRoot, taken: readonly string[]) {
  const members = open.roots.filter((root) => {
    const kind = open.catalogue.types.find((type) => type.id === root.typeId);
    return root.id !== open.root && !root.deprecated && kind?.relationMember === true && !kind.relation;
  });
  return [...members.map((root) => ({ who: referenceTo(open.root, root.id), name: root.name })), { who: READER, name: es.rootPage.properties.reader }].filter(
    (one) => !taken.includes(one.who),
  );
}

export function KnowsEditor({ open, property }: { open: OpenRoot; property: PropertyView }) {
  const [adding, setAdding] = useState(false);
  const [chosen, setChosen] = useState<string | null>(null);
  const people = knowersOf(open.root, property, open.nodes, open.roots);
  const person = people.find((one) => one.who === chosen) ?? null;
  return (
    <View style={{ gap: 8 }}>
      <Group testID="knowers">
        {people.map((one) => (
          <Row key={one.who} leading={<Dot state={one.dot} />} title={one.name} meta={one.said} current={one.who === chosen} onPress={() => setChosen(chosen === one.who ? null : one.who)} testID={`knower-${one.who}`} />
        ))}
        <Row title={es.rootPage.properties.someoneElse} onPress={() => setAdding(!adding)} testID="someone-else" />
      </Group>
      {adding ? (
        <Group testID="candidates">
          {candidates(open, people.map((one) => one.who)).map((one) => (
            <Row
              key={one.who}
              title={one.name}
              onPress={() => {
                setAdding(false);
                setChosen(one.who);
                void open.session.put(property, emptyOf({ who: one.who, words: ['not-yet'] }));
              }}
              testID={`candidate-${one.who}`}
            />
          ))}
        </Group>
      ) : null}
      {person ? <Person open={open} property={property} person={person} /> : null}
    </View>
  );
}

export function Dot({ state }: { state: Knower['dot'] }) {
  const p = usePalette();
  return (
    <View testID={`dot-${state}`} style={{ width: 10, height: 10, borderRadius: 5, borderWidth: 1, borderColor: p.moss, overflow: 'hidden', backgroundColor: state === 'si' ? p.moss : 'transparent' }}>
      {state === 'medio' ? <View style={{ width: 4, height: 8, backgroundColor: p.moss }} /> : null}
    </View>
  );
}

function Person({ open, property, person }: { open: OpenRoot; property: PropertyView; person: Knower }) {
  const value = property.values[person.index];
  if (!value) return null;
  const state = (next: string) => (next === value.words[0] ? undefined : void open.session.put(property, { ...value, words: [next] }));
  /** What changes later for that person is said from the latest part. */
  const later = () => {
    const open_ = lastPart(open.nodes);
    void open.session.put(property, emptyOf({ who: person.who, words: [person.state], since: open_ ? referenceTo(open.root, open_.id) : null }));
  };
  return (
    <View testID="person">
      <View style={{ gap: 8 }}>
        <Seg label={person.name} value={person.state} options={STATES.map((id) => ({ id, label: es.rootPage.properties.states[id] }))} onChange={state} testID="state" />
        <SinceRow open={open} value={value} choose={(since) => void open.session.moveValue(property, person.index, since)} testID="person-since" />
        <Btn small variant="quiet" label={es.rootPage.since.change} onPress={later} testID="person-later" />
        <Btn small variant="quiet" label={fill(es.rootPage.properties.unlink, { name: person.name })} onPress={() => void open.session.change({ kind: 'removeValue', name: property.name, index: person.index })} testID="person-remove" />
      </View>
    </View>
  );
}

export function PerRootEditor({ open, property, help }: { open: OpenRoot; property: PropertyView; help: string }) {
  const p = usePalette();
  const [adding, setAdding] = useState(false);
  const written = open.state.data.properties.some((one) => sameName(one.name, property.name));
  const boxes = boxesOf({ root: open.root, nodes: open.nodes, roots: open.roots }, property, open.state.data.properties);
  const write = (box: (typeof boxes)[number], words: string) => {
    const saved = box.index === null ? undefined : property.values[box.index];
    void open.session.put(property, saved ? { ...saved, words: [words] } : emptyOf({ of: box.of, words: [words] }));
  };
  const add = (id: string) => {
    setAdding(false);
    void open.session.put(property, emptyOf({ of: referenceTo(open.root, id), words: [''] }));
  };
  const taken = boxes.flatMap((box) => open.roots.filter((root) => referenceTo(open.root, root.id) === box.of).map((root) => root.id));
  return (
    <View style={{ gap: 4 }}>
      <View style={{ borderRadius: 12, overflow: 'hidden', backgroundColor: p.raised }}>
      {boxes.map((box, at) => (
        <SwipeRow
          key={box.of}
          action={phone.remove}
          onPress={() => (box.index === null || !written ? undefined : void open.session.change({ kind: 'removeValue', name: property.name, index: box.index }))}
          testID={`box-remove-${box.of}`}
        >
          <View style={{ paddingHorizontal: 16, paddingVertical: 10, borderTopWidth: at ? 1 : 0, borderTopColor: p.line, backgroundColor: p.raised }}>
            <Text style={{ fontSize: 13, color: p.ink3, marginBottom: 4 }}>{box.name}</Text>
            <SavedText testID={`box-${box.of}`} label={box.name} written={box.words} placeholder={help} save={(words) => write(box, words)} multiline bare />
          </View>
        </SwipeRow>
      ))}
      </View>
      {boxes.filter((box) => box.index !== null).map((box) => {
        const value = property.values[box.index ?? 0];
        return value ? <BoxSince key={box.of} open={open} property={property} index={box.index ?? 0} name={box.name} value={value} /> : null;
      })}
      <Btn small variant="quiet" label={es.rootPage.properties.addRoot} onPress={() => setAdding(!adding)} testID="add-box" />
      {adding ? <RootChooser open={open} accepts={[]} chosen={taken} choose={add} /> : null}
    </View>
  );
}

function BoxSince({ open, property, index, name, value }: { open: OpenRoot; property: PropertyView; index: number; name: string; value: PropertyValueView }) {
  const p = usePalette();
  return (
    <View style={{ marginTop: 6 }}>
      <Text style={{ fontSize: 13, color: p.ink3, marginBottom: 4 }}>{name}</Text>
      <SinceRow open={open} value={value} choose={(since) => void open.session.moveValue(property, index, since)} testID={`box-since-${index}`} />
    </View>
  );
}
