// The page of a root from its properties (P6): its header, what it says, its free text and what joins it. A tap on a property
// opens its detail, in a sheet on the iPhone and at the right on the iPad.
import { es, fill } from '@ui/copy/es';
import { initials } from '@ui/rules/connections';
import { heldLine, kindIcon, knowersOf, boxesOf, linksOf, sinceLine, unreadHeading, type RootRow, rowsOf } from '@ui/rules/root-page';
import { kindOf, latest, resolvePath, words } from '@ui/rules/properties';
import { momentWords } from '@ui/rules/seasons';
import type { SearchResult } from '@engine/bindings';
import { router } from 'expo-router';
import { useState } from 'react';
import { ActionSheetIOS, Pressable, Text, View, useWindowDimensions } from 'react-native';

import { rootPageWords as phone } from '../model/copy';
import { openRoot } from '../screens/Roots';
import { Found } from '../search/found';
import { usePalette } from '../theme/palette';
import { useAutosave } from '../ui/autosave';
import { Box } from '../ui/field';
import { Icon } from '../ui/Icon';
import { Btn, Card, Foot, Group, prose, Sec } from '../ui/kit';
import { Ini } from '../ui/roots-kit';
import { AddProperty } from './add-property';
import { Along, Appears } from './along';
import type { Ends } from './connection-detail';
import { ConnectPanel, Connections, ShownConnection } from './connections';
import { PropertySheet } from './property-sheet';
import { SwitchTemplate } from './switch-template';
import { Prose } from './prose';
import { templateTitle, usePagesSpace, type OpenRoot } from './use-root';

export type Shown =
  | { readonly kind: 'property'; readonly name: string }
  | { readonly kind: 'add' }
  | { readonly kind: 'switch' }
  | { readonly kind: 'connection'; readonly id: string }
  | { readonly kind: 'connect'; readonly ends: Ends }
  | null;

const inRoot = (id: string) => (result: SearchResult): boolean => result.place.area === 'roots' && result.place.rootId === id;

export function RootHeader({ open, show, tone }: { open: OpenRoot; show: (next: Shown) => void; tone: number }) {
  const p = usePalette();
  const here = inRoot(open.root);
  const badge = open.status === 'stable' ? es.roots.firm : open.status === 'draft' ? es.roots.draft : open.status === 'deprecated' ? es.roots.deprecated : null;
  return (
    <View style={{ marginTop: 4, marginHorizontal: 4, marginBottom: 6 }}>
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: 14 }}>
        <Ini text={initials(open.name)} icon={kindIcon(open.catalogue.types.find((type) => type.id === open.template?.id))} size={64} toneAt={tone} />
        <View style={{ flex: 1 }}>
          <Text accessibilityRole="header" style={[prose(true, 28), { fontSize: 28, lineHeight: 34, color: p.ink }]}>
            <Found text={open.name} here={here} />
          </Text>
          <View style={{ flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', gap: 8 }}>
            <Pressable testID="template-name" accessibilityRole="button" accessibilityLabel={templateTitle(open)} onPress={() => templateMenu(open, show)} hitSlop={{ top: 10, bottom: 10 }} style={{ flexDirection: 'row', alignItems: 'center', gap: 4, minHeight: 24 }}>
              <Text style={{ fontSize: 14, color: p.ink3 }}>{templateTitle(open)}</Text>
              <Icon name="chevron-down" size={14} color={p.ink3} />
            </Pressable>
            {badge ? <Badge words={badge} firm={open.status === 'stable'} /> : null}
          </View>
        </View>
      </View>
      <Description open={open} />
      <Aliases open={open} />
    </View>
  );
}

/** The state of the root: «Firme» in green on its tint, the others quiet. */
function Badge({ words, firm }: { words: string; firm: boolean }) {
  const p = usePalette();
  return (
    <Text style={{ fontSize: 13, fontWeight: firm ? '600' : '400', color: firm ? p.mossInk : p.ink3, paddingHorizontal: 8, paddingVertical: 2, borderRadius: 8, overflow: 'hidden', backgroundColor: firm ? p.mossTint : p.sunk }}>
      {words}
    </Text>
  );
}

function templateMenu(open: OpenRoot, show: (next: Shown) => void): void {
  const copy = es.rootPage.properties;
  const template = open.template;
  const options = [template ? fill(copy.editTemplate, { template: template.title }) : null, copy.changeTemplate].filter((one): one is string => one !== null);
  ActionSheetIOS.showActionSheetWithOptions({ options: [...options, es.templates.cancel], cancelButtonIndex: options.length }, (index) => {
    if (options[index] === copy.changeTemplate) show({ kind: 'switch' });
    else if (options[index] && template) router.push({ pathname: '/plantillas', params: { work: open.work, template: template.id } });
  });
}

/** «En una línea», saved as she writes it. */
export function Description({ open }: { open: OpenRoot }) {
  const p = usePalette();
  const field = useAutosave(open.state.page.description, (words) => void open.session.change({ kind: 'describe', words }));
  return (
    <Box
      testID="description"
      accessibilityLabel={es.rootPage.properties.description}
      placeholder={es.rootPage.properties.descriptionHint}
      value={field.text}
      onChangeText={field.type}
      onBlur={field.flush}
      multiline
      style={[prose(false), { marginTop: 8, minHeight: 0, paddingHorizontal: 0, paddingVertical: 0, backgroundColor: 'transparent', boxShadow: 'none', color: p.ink2 }]}
    />
  );
}

function Aliases({ open }: { open: OpenRoot }) {
  const p = usePalette();
  const [adding, setAdding] = useState(false);
  const space = usePagesSpace();
  const add = (alias: string) => {
    setAdding(false);
    const named = alias.trim();
    if (!named || !space) return;
    open.session.addAlias(named);
  };
  return (
    <View style={{ flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', columnGap: 6 }}>
      {open.aliases.map((alias) => (
        <View key={alias} style={{ minHeight: 28, paddingLeft: 10, borderRadius: 14, backgroundColor: p.sunk, flexDirection: 'row', alignItems: 'center' }}>
          <Text style={{ flexShrink: 1, fontSize: 13, color: p.ink2 }}>{alias}</Text>
          <Pressable
            testID={`drop-alias-${alias}`}
            accessibilityRole="button"
            accessibilityLabel={fill(es.roots.dropAlias, { name: alias })}
            onPress={() => open.session.removeAlias(alias)}
            hitSlop={{ top: 8, bottom: 8 }}
            style={{ minWidth: 32, minHeight: 28, alignItems: 'center', justifyContent: 'center' }}
          >
            <Icon name="x" size={14} color={p.ink3} />
          </Pressable>
        </View>
      ))}
      {adding ? (
        <Box testID="alias-field" accessibilityLabel={es.roots.alias} placeholder={es.roots.alias} autoFocus returnKeyType="done" onSubmitEditing={(event) => add(event.nativeEvent.text)} onBlur={() => setAdding(false)} style={{ minWidth: 140 }} />
      ) : (
        <Pressable testID="add-alias" accessibilityRole="button" accessibilityLabel={es.roots.addAlias} onPress={() => setAdding(true)} hitSlop={{ top: 8, bottom: 8 }} style={{ minHeight: 28, justifyContent: 'center' }}>
          <Text style={{ fontSize: 14, color: p.moss }}>+ {es.roots.alias}</Text>
        </Pressable>
      )}
    </View>
  );
}

/** What waits and could not be written, beside what the file says, and the way to let it go. */
export function Issue({ open }: { open: OpenRoot }) {
  const p = usePalette();
  if (!open.state.issue) return null;
  return (
    <Card ring testID="root-issue" style={{ marginBottom: 10 }}>
      <Text accessibilityRole="alert" style={{ fontSize: 15, lineHeight: 20, color: p.ink }}>
        {open.state.issue === 'conflict' ? es.roots.conflict : es.roots.saveFailed}
      </Text>
      {open.state.held.map((write, index) => (
        <Text key={index} selectable style={{ marginTop: 4, fontSize: 15, color: p.ink2 }}>
          {heldLine(write, open.shortName, open.roots)}
        </Text>
      ))}
      <Btn small variant="secondary" label={es.roots.discard} onPress={() => open.session.discard()} testID="discard" style={{ marginTop: 10, alignSelf: 'flex-start' }} />
    </Card>
  );
}

/** What a row of the card says of its property now. */
export function saidBy(open: OpenRoot, row: RootRow): string {
  const { property } = row;
  const kind = kindOf(property.holds);
  if (kind === 'who-knows') {
    return knowersOf(open.root, property, open.nodes, open.roots).map((one) => `${one.name} · ${one.said || es.rootPage.properties.states[one.state as 'knows']}`).join('\n');
  }
  if (kind === 'text-per-root') {
    return boxesOf({ root: open.root, nodes: open.nodes, roots: open.roots }, property, open.state.data.properties).filter((box) => box.words).map((box) => `${box.name}: ${box.words}`).join('\n');
  }
  const now = latest(open.root, property, open.nodes)[0]?.now.value;
  if (!now) return '';
  if (kind === 'root') return linksOf(open.root, now.words, open.roots).map((link) => link.name).join(', ');
  if (kind === 'moment') return open.nodes.find((node) => node.id === resolvePath(open.root, now.words[0] ?? ''))?.code ?? momentWords(words(now));
  return kind === 'list' ? now.words.join('\n') : words(now);
}

function PropertyRow({ open, row, first, press }: { open: OpenRoot; row: RootRow; first: boolean; press: () => void }) {
  const p = usePalette();
  // At the largest text the name goes over the value: beside it, a word would break in the middle.
  const stacked = useWindowDimensions().fontScale > 1.6;
  const said = saidBy(open, row);
  const since = sinceLine(open.root, row.property, open.nodes, open.roots);
  const links = kindOf(row.property.holds) === 'root' ? linksOf(open.root, latest(open.root, row.property, open.nodes)[0]?.now.value.words ?? [], open.roots) : [];
  return (
    <Pressable
      testID={`property-${row.property.name}`}
      accessibilityRole="button"
      accessibilityLabel={[row.property.name, said, since?.text].filter(Boolean).join(', ')}
      onPress={press}
      style={{ flexDirection: stacked ? 'column' : 'row', gap: stacked ? 2 : 12, minHeight: 44, paddingVertical: 11, paddingHorizontal: 16 }}
    >
      {first ? null : <View style={{ position: 'absolute', top: 0, left: 16, right: 0, height: 1, backgroundColor: p.line }} />}
      <Text style={{ width: stacked ? undefined : 104, fontSize: 15, lineHeight: 22, color: p.ink3 }}>{row.property.name}</Text>
      <View style={{ flex: stacked ? undefined : 1, minWidth: 0 }}>
        {links.length ? <Links open={open} links={links} /> : (
          <Text style={{ fontSize: 16, lineHeight: 22, color: said ? p.ink : p.ink3 }}>
            {said ? <Found text={said} here={inRoot(open.root)} /> : row.template?.help || es.rootPage.properties.empty}
          </Text>
        )}
        {since ? <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{since.text}</Text> : null}
      </View>
    </Pressable>
  );
}

/** A root a property names opens from its name, dotted under. */
function Links({ open, links }: { open: OpenRoot; links: ReturnType<typeof linksOf> }) {
  const p = usePalette();
  return (
    <Text style={{ fontSize: 16, lineHeight: 22, color: p.ink }}>
      {links.map((link, index) => (
        <Text key={link.written}>
          {index ? ', ' : ''}
          <Text
            accessibilityRole={link.id ? 'link' : undefined}
            onPress={link.id ? () => openRoot(open.work, link.id ?? '') : undefined}
            style={link.id ? { textDecorationLine: 'underline', textDecorationStyle: 'dotted', textDecorationColor: p.moss } : undefined}
          >
            {link.name}
          </Text>
        </Text>
      ))}
    </Text>
  );
}

export function Properties({ open, show, without }: { open: OpenRoot; show: (next: Shown) => void; without?: (row: RootRow) => boolean }) {
  const rows = without ? open.rows.filter((row) => !without(row)) : open.rows;
  return (
    <>
      <Sec>{phone.properties}</Sec>
      <Unread entries={open.state.data.unread} />
      <Group testID="card-fields">
        {rows.map((row, index) => (
          <PropertyRow key={row.property.name} open={open} row={row} first={index === 0} press={() => show({ kind: 'property', name: row.property.name })} />
        ))}
      </Group>
      <AddRow onPress={() => show({ kind: 'add' })} />
      {open.state.data.unknownTemplate ? (
        <View style={{ marginTop: 8, alignItems: 'flex-start' }}>
          <Foot>{es.rootPage.properties.unknownTemplate}</Foot>
          <Btn small variant="secondary" label={es.rootPage.properties.chooseTemplate} onPress={() => show({ kind: 'switch' })} testID="choose-template" />
        </View>
      ) : null}
    </>
  );
}

/** Entries of the header that do not read as properties: how many, and their text as it stands, only to read. */
function Unread({ entries }: { entries: readonly string[] }) {
  const p = usePalette();
  const [shown, setShown] = useState(false);
  const copy = es.roots.unread;
  if (!entries.length) return null;
  return (
    <Card testID="unread" style={{ marginBottom: 10 }}>
      <Text accessibilityRole="alert" style={{ fontSize: 15, fontWeight: '600', color: p.ink }}>{unreadHeading(entries.length)}</Text>
      <Text style={{ marginTop: 4, fontSize: 14, lineHeight: 20, color: p.ink2 }}>{copy.detail}</Text>
      <Btn small variant="secondary" label={entries.length === 1 ? copy.showOne : copy.show} onPress={() => setShown(!shown)} testID="unread-show" style={{ marginTop: 10, alignSelf: 'flex-start' }} />
      {shown
        ? entries.map((entry, index) => (
            <Text key={index} selectable style={{ marginTop: 8, padding: 10, borderRadius: 8, overflow: 'hidden', backgroundColor: p.sunk, fontFamily: 'Menlo', fontSize: 12, color: p.ink }}>
              {entry}
            </Text>
          ))
        : null}
    </Card>
  );
}

function AddRow({ onPress }: { onPress: () => void }) {
  const p = usePalette();
  return (
    <Pressable testID="add-property-row" accessibilityRole="button" accessibilityLabel={es.rootPage.properties.add} onPress={onPress} style={{ flexDirection: 'row', alignItems: 'center', gap: 8, minHeight: 44, paddingHorizontal: 4 }}>
      <Icon name="plus" size={16} color={p.moss} />
      <Text style={{ fontSize: 16, color: p.moss }}>{es.rootPage.properties.add}</Text>
    </Pressable>
  );
}

/** A property that says nothing yet, which the card keeps out of sight: asked for by name («Ponerle fecha»), it opens all the same. */
function unsaidRow(open: OpenRoot, name: string): RootRow | undefined {
  return rowsOf(open.state.data.properties, open.template?.properties ?? [], () => true, [name]).find((one) => one.property.name === name);
}

/** The detail she opened. */
export function RootDetail({ open, shown, show }: { open: OpenRoot; shown: Shown; show: (next: Shown) => void }) {
  if (!shown) return null;
  const close = () => show(null);
  if (shown.kind === 'add') return <AddProperty open={open} close={close} select={(name) => show({ kind: 'property', name })} />;
  if (shown.kind === 'switch') return <SwitchTemplate open={open} close={close} />;
  if (shown.kind === 'connect') return <ConnectPanel open={open} ends={shown.ends} close={close} />;
  if (shown.kind === 'connection') return <ShownConnection open={open} id={shown.id} change={(ends) => show({ kind: 'connect', ends })} close={close} />;
  const row = open.rows.find((one) => one.property.name === shown.name) ?? unsaidRow(open, shown.name);
  return row ? <PropertySheet open={open} row={row} close={close} /> : null;
}

/** «Conexiones», «Sabe» and «Cómo cambia»: what joins the root to the rest of the work. */
export function Joins({ open, show }: { open: OpenRoot; show: (next: Shown) => void }) {
  return (
    <>
      <Connections open={open} show={show} />
      <Along open={open} show={(name) => show({ kind: 'property', name })} />
    </>
  );
}

/** `joined` false leaves what joins it to the column beside; «Aparece» closes the page. */
export function RootBody({ open, show, joined = true }: { open: OpenRoot; show: (next: Shown) => void; joined?: boolean }) {
  return (
    <>
      <Issue open={open} />
      <Properties open={open} show={show} />
      <Prose open={open} />
      {open.state.fresh ? <Foot style={{ marginHorizontal: 4 }}>{es.rootPage.properties.saved}</Foot> : null}
      {joined ? <Joins open={open} show={show} /> : null}
      <Appears open={open} />
    </>
  );
}
