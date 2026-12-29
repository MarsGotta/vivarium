// One root or several (P6): chosen from those the property accepts first, made here in draft when it is not there. A moment is a
// part of the text, or anything else as she says it.
import { es, fill } from '@ui/copy/es';
import { plainName, referenceTo } from '@ui/rules/properties';
import { linksOf, type Linked } from '@ui/rules/root-page';
import type { TemplatePropertyView } from '@engine/bindings';
import { useState } from 'react';
import { Text, View } from 'react-native';

import { today } from '../model/clock';
import { rootPageWords as phone } from '../model/copy';
import { usePalette } from '../theme/palette';
import { Box } from '../ui/field';
import { Btn, Group, Row } from '../ui/kit';
import type { EditorProps } from './editors-plain';
import { usePagesSpace, type OpenRoot } from './use-root';

/** A root made from here is born in draft, of the template the property asks for, or blank. */
export function useMakeRoot(open: OpenRoot): (name: string, type: string) => string | null {
  const space = usePagesSpace();
  return (name, type) => {
    if (!space || !name.trim()) return null;
    try {
      const made = JSON.parse(space.createRoot(open.work, type, name.trim(), today())) as { summary: { id: string } };
      return made.summary.id;
    } catch {
      open.session.tell(es.roots.createFailed);
      return null;
    }
  };
}

export function RootLinksEditor({ open, value, say, template }: EditorProps & { open: OpenRoot; template: TemplatePropertyView | null }) {
  const links = linksOf(open.root, value.words, open.roots);
  const words = value.words.filter((word) => word !== '');
  const make = useMakeRoot(open);
  const newRoot = (name: string) => make(name, template?.accepts[0] ?? 'Root');
  const choose = (id: string) => {
    const written = referenceTo(open.root, id);
    if (words.includes(written)) say(words.filter((word) => word !== written));
    else say(template?.howMany === 'one' ? [written] : [...words, written]);
  };
  const again = (link: Linked) => {
    const id = newRoot(link.name);
    if (id) say(words.map((word) => (word === link.written ? referenceTo(open.root, id) : word)));
  };
  return (
    <View style={{ gap: 8 }}>
      {links.filter((link) => !link.id).map((link) => (
        <Unlinked key={link.written} link={link} again={() => again(link)} asText={() => say(words.map((word) => (word === link.written ? link.name : word)))} drop={() => say(words.filter((word) => word !== link.written))} />
      ))}
      <RootChooser open={open} accepts={template?.accepts ?? []} chosen={links.flatMap((link) => (link.id ? [link.id] : []))} choose={choose} make={(name) => {
        const id = newRoot(name);
        if (id) choose(id);
      }} />
    </View>
  );
}

function Unlinked({ link, again, asText, drop }: { link: Linked; again: () => void; asText: () => void; drop: () => void }) {
  const p = usePalette();
  return (
    <View style={{ gap: 6 }}>
      <Text style={{ fontSize: 15, color: p.ink }}>{link.gone ? fill(es.rootPage.properties.gone, { name: link.name }) : link.name}</Text>
      <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 8 }}>
        {link.gone ? (
          <>
            <Btn small variant="secondary" label={es.rootPage.properties.createAgain} onPress={again} testID="gone-again" />
            <Btn small variant="quiet" label={es.rootPage.properties.leaveAsText} onPress={asText} testID="gone-text" />
          </>
        ) : null}
        <Btn small variant="quiet" label={fill(es.rootPage.properties.unlink, { name: link.name })} onPress={drop} testID="gone-drop" />
      </View>
    </View>
  );
}

/** The search on top, the roots the template asks for first, a check on those chosen, and making one. */
export function RootChooser({ open, accepts, chosen, choose, make }: { open: OpenRoot; accepts: readonly string[]; chosen: readonly string[]; choose: (id: string) => void; make?: (name: string) => void }) {
  const [query, setQuery] = useState('');
  const rank = (type: string) => (accepts.includes(type) ? 0 : 1);
  const found = open.roots
    .filter((root) => root.id !== open.root && !root.deprecated && plainName(root.name).includes(plainName(query)))
    .sort((left, right) => rank(left.typeId) - rank(right.typeId));
  const shown = query ? found : found.filter((root) => chosen.includes(root.id) || !accepts.length || accepts.includes(root.typeId)).slice(0, 8);
  const name = query.trim();
  return (
    <View style={{ gap: 6 }}>
      <Box testID="root-search" accessibilityLabel={es.rootPage.properties.search} placeholder={es.roots.name} value={query} onChangeText={setQuery} autoCorrect={false} />
      <Group testID="root-choices">
        {shown.map((root) => (
          <Row key={root.id} title={root.name} meta={chosen.includes(root.id) ? '✓' : undefined} current={chosen.includes(root.id)} onPress={() => choose(root.id)} testID={`pick-${root.id}`} />
        ))}
        {make ? (
          <Row title={name ? fill(es.rootPage.properties.createRoot, { name }) : phone.newRoot} onPress={() => make(name)} dimmed={!name} testID="pick-create" />
        ) : null}
      </Group>
    </View>
  );
}

export { MomentEditor } from './moment';
