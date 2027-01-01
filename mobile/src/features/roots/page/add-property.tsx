// «Añadir una propiedad»: what the template still offers, what other roots use, or a new one (E135, E136).
import { es, fill } from '@ui/copy/es';
import { KINDS, plainName, type Kind } from '@ui/rules/roots/properties';
import { propertyName } from '@ui/rules/roots/root-page';
import { useState } from 'react';
import { Pressable, Text, View } from 'react-native';

import { usePalette } from '../../../theme/palette';
import { Box, Labelled } from '../../../ui/field';
import { Icon } from '../../../ui/Icon';
import { Btn, Foot, Group, Row, Sec } from '../../../ui/kit';
import { Panel } from '../../../ui/panel';
import type { OpenRoot } from './use-root';

const kindCopy = (holds: string) => es.rootPage.kinds[(KINDS as readonly string[]).includes(holds) ? (holds as Kind) : 'text'];

export function AddProperty({ open, close, select }: { open: OpenRoot; close: () => void; select: (name: string) => void }) {
  const [query, setQuery] = useState('');
  const [creating, setCreating] = useState(false);
  const copy = es.rootPage.properties;
  const matches = (name: string) => plainName(name).includes(plainName(query));
  const offers = [
    { label: fill(copy.fromTemplate, { template: open.template?.title ?? '' }), items: open.missing.filter((one) => matches(one.name)) },
    { label: copy.fromOthers, items: open.others.filter((one) => matches(one.name)) },
  ];
  /** A name the root already has, however it is capitalized or accented: it offers to go to it. */
  const taken = open.rows.find((row) => plainName(row.property.name) === plainName(query))?.property.name ?? null;
  const take = (name: string, holds: string, said = false) => {
    close();
    void open.session.add(name, holds);
    if (!said) open.session.tell(fill(copy.added, { property: name, name: open.shortName }));
    select(name);
  };
  if (creating) return <NewProperty open={open} name={query} taken={taken} setName={setQuery} back={() => setCreating(false)} close={close} take={take} go={(name) => (close(), select(name))} />;
  const name = query.trim();
  return (
    <Panel testID="add-property" grouped title={copy.add} close={{ label: copy.close, onPress: close }}>
      <Box testID="property-search" accessibilityLabel={copy.search} placeholder={copy.search} value={query} onChangeText={setQuery} />
      {offers.map((group) =>
        group.items.length ? (
          <View key={group.label}>
            <Sec>{group.label}</Sec>
            <Group>
              {group.items.map((one) => (
                <Row key={one.name} icon={kindCopy(one.holds).icon} title={one.name} meta={kindCopy(one.holds).label} onPress={() => take(one.name, one.holds)} testID={`offer-${one.name}`} />
              ))}
            </Group>
          </View>
        ) : null,
      )}
      {offers.every((group) => !group.items.length) ? <Foot>{copy.none}</Foot> : null}
      <Group style={{ marginTop: 12 }}>
        {taken ? (
          <Row icon="arrow-right" title={fill(copy.goTo, { property: taken })} onPress={() => (close(), select(taken))} testID="go-to" />
        ) : (
          <Row icon="plus" title={name ? fill(copy.create, { name }) : copy.createNew} onPress={() => setCreating(true)} testID="create-property" />
        )}
      </Group>
    </Panel>
  );
}

interface NewProps {
  readonly open: OpenRoot;
  readonly name: string;
  readonly taken: string | null;
  readonly setName: (name: string) => void;
  readonly back: () => void;
  readonly close: () => void;
  readonly take: (name: string, holds: string, said?: boolean) => void;
  readonly go: (name: string) => void;
}

function NewProperty({ open, name, taken, setName, back, close, take, go }: NewProps) {
  const copy = es.rootPage.properties;
  const [holds, setHolds] = useState<Kind>('text');
  const [forAll, setForAll] = useState(false);
  const create = () => {
    if (!name.trim() || taken) return;
    const named = propertyName(name);
    if (forAll && open.template && !open.session.addForAll(open.template, named, holds)) return;
    take(named, holds, forAll);
  };
  const others = open.roots.filter((root) => root.typeId === open.template?.id && root.id !== open.root).length;
  return (
    <Panel testID="new-property" grouped title={copy.newTitle} back={back} close={{ label: copy.close, onPress: close }}>
      <Labelled label={copy.name} note={taken ? fill(copy.repeated, { name: open.shortName, property: taken }) : undefined}>
        <Box testID="new-property-name" accessibilityLabel={copy.name} value={name} onChangeText={setName} autoFocus />
      </Labelled>
      <HoldsRows holds={holds} pick={setHolds} />
      <Labelled label={copy.where}>
        <Group>
          <Row icon={forAll ? 'circle' : 'circle-dot'} current={false} title={fill(copy.onlyHere, { name: open.shortName })} onPress={() => setForAll(false)} testID="where-here" />
          {open.template ? <Row icon={forAll ? 'circle-dot' : 'circle'} title={fill(copy.inTemplate, { template: open.template.title })} detail={fill(copy.inTemplateOthers, { count: String(others) })} onPress={() => setForAll(true)} testID="where-template" /> : null}
        </Group>
      </Labelled>
      <View style={{ marginTop: 16 }}>
        {taken ? (
          <Btn wide label={fill(copy.goTo, { property: taken })} onPress={() => go(taken)} testID="new-go" />
        ) : (
          <Btn wide label={copy.confirmAdd} disabled={!name.trim()} onPress={create} testID="new-confirm" />
        )}
      </View>
    </Panel>
  );
}

/** «Qué guarda»: the kinds as the desktop says them, one chip each. */
export function HoldsRows({ holds, pick }: { holds: string; pick: (kind: Kind) => void }) {
  const p = usePalette();
  return (
    <Labelled label={es.rootPage.properties.holds} note={kindCopy(holds).says}>
      <View testID="holds" style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 8 }}>
        {KINDS.map((kind) => (
          <Pressable
            key={kind}
            testID={`holds-${kind}`}
            accessibilityRole="button"
            accessibilityLabel={es.rootPage.kinds[kind].label}
            accessibilityState={{ selected: kind === holds }}
            onPress={() => pick(kind)}
            style={{ flexDirection: 'row', alignItems: 'center', gap: 6, minHeight: 36, paddingHorizontal: 12, borderRadius: 18, borderWidth: 1, borderColor: p.line, backgroundColor: kind === holds ? p.mossTint : p.raised }}
          >
            <Icon name={es.rootPage.kinds[kind].icon} size={15} color={kind === holds ? p.mossInk : p.ink2} />
            <Text style={{ fontSize: 15, fontWeight: kind === holds ? '600' : '400', color: kind === holds ? p.mossInk : p.ink2 }}>{es.rootPage.kinds[kind].label}</Text>
          </Pressable>
        ))}
      </View>
    </Labelled>
  );
}
