// The detail of one property: its values, the latest first, each written in place with since when it holds; then where it lives.
import { es, fill } from '@ui/copy/es';
import { kindOf, resolvePath, words } from '@ui/rules/properties';
import { changesFrom, earlierNote, latestFirst, takenSince, type RootRow } from '@ui/rules/root-page';
import type { PropertyValueView } from '@engine/bindings';
import { useState } from 'react';
import { Pressable, Text, View } from 'react-native';

import { usePalette } from '../theme/palette';
import { Icon } from '../ui/Icon';
import { Btn, Card } from '../ui/kit';
import { Panel } from '../ui/panel';
import { MomentEditor, RootLinksEditor } from './editors-linked';
import { KnowsEditor, PerRootEditor } from './editors-people';
import { ListEditor, OptionEditor, TextEditor } from './editors-plain';
import { AskSince, SinceChoices, SinceClash, SinceRow, type SinceAsk } from './since';
import type { OpenRoot } from './use-root';

const emptyOf = (since: string | null): PropertyValueView => ({ words: [], since, source: null, of: null, who: null });

interface SheetProps {
  readonly open: OpenRoot;
  readonly row: RootRow;
  readonly close: () => void;
}

export function PropertySheet({ open, row, close }: SheetProps) {
  const kind = kindOf(row.property.holds);
  const info = es.rootPage.kinds[kind ?? 'text'];
  const where = row.template && open.template
    ? fill(es.rootPage.properties.ofTemplate, { template: open.template.title })
    : fill(es.rootPage.properties.onlyOfRoot, { name: open.shortName });
  const [asked, ask] = useState<SinceAsk | null>(null);
  return (
    <Panel
      testID="property-sheet"
      grouped
      title={asked ? es.rootPage.since.whenFrom : row.property.name}
      meta={asked ? undefined : `${info.label} · ${where}`}
      back={asked ? () => ask(null) : undefined}
      close={{ label: es.rootPage.properties.close, onPress: close }}
    >
      {asked ? <SinceChoices open={open} asked={asked} done={() => ask(null)} /> : null}
      {/* Kept while she chooses, so that a value she is adding is still there when she comes back. */}
      <AskSince.Provider value={ask}>
      <View style={{ marginTop: 10, gap: 12, display: asked ? 'none' : 'flex' }}>
        {row.template?.help ? <Help text={row.template.help} /> : null}
        {kind === 'who-knows' ? <KnowsEditor open={open} property={row.property} /> : null}
        {kind === 'text-per-root' ? <PerRootEditor open={open} property={row.property} help={row.template?.help ?? ''} /> : null}
        {kind !== 'who-knows' && kind !== 'text-per-root' ? <Values open={open} row={row} /> : null}
        <Help text={es.rootPage.properties.saved} />
        <Where open={open} row={row} close={close} />
      </View>
      </AskSince.Provider>
    </Panel>
  );
}

function Help({ text }: { text: string }) {
  const p = usePalette();
  return <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{text}</Text>;
}

interface Item {
  readonly index: number | null;
  readonly value: PropertyValueView;
}

/** The values, the latest first; a new one she is writing, and one to write on when there is none, stand above them. */
function cardsOf(open: OpenRoot, row: RootRow, draft: { since: string | null } | null): Item[] {
  const ordered: Item[] = latestFirst(open.root, row.property, open.nodes);
  const waiting = draft ?? (ordered.length ? null : { since: null });
  const said = waiting && ordered.some((card) => card.value.since === waiting.since);
  return waiting && !said ? [{ index: null, value: emptyOf(waiting.since) }, ...ordered] : ordered;
}

interface Clash {
  readonly index: number;
  readonly since: string | null;
  readonly now: string;
  readonly where: string;
}

function Values({ open, row }: { open: OpenRoot; row: RootRow }) {
  const [draft, setDraft] = useState<{ since: string | null } | null>(null);
  const [clash, setClash] = useState<Clash | null>(null);
  const p = usePalette();
  const cards = cardsOf(open, row, draft);
  const footnote = earlierNote(open.root, row.property, open.nodes);
  const move = (index: number, since: string | null) => void open.session.moveValue(row.property, index, since);
  const choose = (card: Item, since: string | null) => {
    if (since === card.value.since) return;
    const other = takenSince(row.property, card.index, since);
    if (other && card.index !== null) {
      const where = open.nodes.find((node) => node.id === resolvePath(open.root, since ?? ''))?.code ?? es.rootPage.since.always;
      return setClash({ index: card.index, since, now: words(other), where });
    }
    if (card.index === null) setDraft({ since });
    else move(card.index, since);
  };
  return (
    <View style={{ gap: 10 }}>
      {cards.map((card, at) => (
        <ValueCard key={card.value.since ?? ''} open={open} row={row} card={card} first={at === 0} choose={(since) => choose(card, since)} />
      ))}
      {clash ? <SinceClash property={row.property.name} where={clash.where} now={clash.now} change={() => (setClash(null), move(clash.index, clash.since))} carry={() => setClash(null)} /> : null}
      {footnote ? <Help text={footnote} /> : null}
      {cards.some((card) => card.index !== null) ? (
        <Pressable testID="change-later" accessibilityRole="button" accessibilityLabel={es.rootPage.since.change} onPress={() => setDraft({ since: changesFrom(open.root, row.property, open.nodes) })} style={{ flexDirection: 'row', alignItems: 'center', gap: 8, minHeight: 44, paddingHorizontal: 4 }}>
          <Icon name="plus" size={18} color={p.moss} />
          <Text style={{ fontSize: 17, color: p.moss }}>{es.rootPage.since.change}</Text>
        </Pressable>
      ) : null}
    </View>
  );
}

function ValueCard({ open, row, card, first, choose }: { open: OpenRoot; row: RootRow; card: Item; first: boolean; choose: (since: string | null) => void }) {
  const testID = `value-${card.index ?? 'new'}`;
  const body = (
    <View style={{ gap: 8 }}>
      <ValueEditor open={open} row={row} value={card.value} />
      <SinceRow open={open} value={card.value} choose={choose} testID={`since-${card.index ?? 'new'}`} after={<Source open={open} value={card.value} />} />
    </View>
  );
  // Rows of their own are their own card: a frame around them would be a second one.
  if (ROWS.has(kindOf(row.property.holds) ?? '')) return <View testID={testID}>{body}</View>;
  return (
    <Card ring={first} testID={testID}>
      {body}
    </Card>
  );
}

const ROWS: ReadonlySet<string> = new Set(['option', 'root', 'moment']);

/** The editor of what the property holds; what Vivarium does not know is shown as text and not touched. */
function ValueEditor({ open, row, value }: { open: OpenRoot; row: RootRow; value: PropertyValueView }) {
  const label = row.property.name;
  const say = (said: string[]) => void open.session.put(row.property, { ...value, words: said });
  const template = row.template;
  switch (kindOf(row.property.holds)) {
    case 'list':
      return <ListEditor label={label} value={value} say={say} />;
    case 'option':
      return (
        <OptionEditor label={label} value={value} say={say} options={template?.options ?? row.property.options}
          editOptions={(options) => void open.session.change({ kind: 'options', name: label, options })} />
      );
    case 'root':
      return <RootLinksEditor open={open} label={label} value={value} say={say} template={template} />;
    case 'moment':
      return <MomentEditor open={open} label={label} value={value} say={say} />;
    default:
      return <TextEditor label={label} value={value} say={say} placeholder={template?.help} readOnly={kindOf(row.property.holds) === null} />;
  }
}

/** «Sale de 3 (I)»: the part the value was taken from. */
function Source({ open, value }: { open: OpenRoot; value: PropertyValueView }) {
  const p = usePalette();
  const resource = open.state.page.sources.find((one) => one.id === value.source)?.resource;
  const id = resource ? resolvePath(open.root, resource) : null;
  const node = open.nodes.find((one) => one.id === id);
  if (!node) return null;
  return <Text style={{ fontSize: 13, color: p.ink3 }}>{fill(es.rootPage.since.comesFrom, { where: node.code })}</Text>;
}

/** Where the property lives: adding it to the template, or taking it out of this root. */
function Where({ open, row, close }: SheetProps) {
  if (!row.written) return null;
  const template = open.template && !row.template ? open.template : null;
  const remove = () => {
    close();
    void open.session.remove(row.property.name, open.shortName);
  };
  return (
    <View style={{ gap: 4 }}>
      {template ? (
        <Btn small variant="secondary" label={fill(es.rootPage.properties.addToTemplate, { template: template.title })} onPress={() => open.session.addForAll(template, row.property.name, row.property.holds)} testID="add-to-template" />
      ) : null}
      <Pressable testID="remove-property" accessibilityRole="button" onPress={remove} style={{ minHeight: 44, justifyContent: 'center' }}>
        <Quiet label={fill(es.rootPage.properties.removeFrom, { name: open.shortName })} />
      </Pressable>
    </View>
  );
}

function Quiet({ label }: { label: string }) {
  const p = usePalette();
  return <Text style={{ fontSize: 17, textAlign: 'center', color: p.moss }}>{label}</Text>;
}
