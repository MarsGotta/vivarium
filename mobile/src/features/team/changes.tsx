// A card of changes the app itself would make, as the desktop's chat shows it: one line each, and nothing is done until she
// accepts it. The Mac writes it; this phone only sends what she saw and what she decided.
import { useState } from 'react';
import { Text, TextInput, View } from 'react-native';
import { es, fill } from '@ui/copy/es';
import { proposedCopy } from '@ui/copy/proposed';
import type { ChangeCard, ChangeItem } from '@engine/bindings';
import { changeWords, editable, ofRoots } from '@ui/rules/team/proposed-change';

import type { Outcome } from '../../platform/waits';
import { usePalette } from '../../theme/palette';
import { Icon } from '../../ui/Icon';
import { WaitButton } from '../../ui/waits';
import { Pill } from '../../ui/pill';

export interface CardDoing {
  readonly busy: boolean;
  /** The cards she accepted here that can still be taken back. */
  readonly undoable: ReadonlySet<string>;
  readonly apply: (card: ChangeCard, words: readonly (string | null)[]) => Promise<Outcome>;
  readonly reject: (card: ChangeCard) => Promise<Outcome>;
  readonly undo: (card: ChangeCard) => Promise<Outcome>;
}

type Edited = readonly (string | null)[] | null;

interface LineProps {
  readonly item: ChangeItem;
  readonly index: number;
  readonly many: boolean;
  readonly text: string | null | undefined;
  readonly onText: (text: string) => void;
}

/** What one change would do, what it replaces, her words while she edits and why it could not be done. */
function Line({ item, index, many, text, onText }: LineProps) {
  const p = usePalette();
  const { line, details, was } = changeWords(item);
  const open = item.status === 'open';
  const decided = many && !open;
  return (
    <View testID={`change-${index}`} style={{ marginTop: 8 }}>
      <View style={{ flexDirection: 'row', gap: 6 }}>
        {decided ? <Icon name={item.status === 'accepted' ? 'check' : 'x'} size={14} color={p.ink3} /> : null}
        <Text style={{ flex: 1, fontSize: 15, lineHeight: 21, color: p.ink }}>{line}</Text>
      </View>
      {details.map((detail, at) => (
        <Text key={at} style={{ fontSize: 14, lineHeight: 20, color: p.mossInk }}>{detail}</Text>
      ))}
      {was && open ? <Text style={{ fontSize: 14, lineHeight: 20, color: p.ink3 }}>{was}</Text> : null}
      {text != null ? (
        <TextInput
          testID={`change-text-${index}`}
          accessibilityLabel={fill(proposedCopy.text, { number: String(index + 1) })}
          value={text}
          onChangeText={onText}
          multiline
          spellCheck={false}
          autoCorrect={false}
          autoCapitalize="none"
          style={{ marginTop: 6, minHeight: 40, padding: 10, borderRadius: 10, backgroundColor: p.sunk, fontSize: 15, color: p.ink }}
        />
      ) : null}
      {open && item.blocked ? <Text style={{ marginTop: 4, fontSize: 13, color: p.ink2 }}>{proposedCopy.blocked[item.blocked]}</Text> : null}
    </View>
  );
}

/** Accept, edit and reject, while any change of the card waits. */
function Actions({ card, edited, onEdited, doing }: { card: ChangeCard; edited: Edited; onEdited: (edited: Edited) => void; doing: CardDoing }) {
  const texts = card.items.map((item) => editable(item.change));
  const label = card.items.length > 1 ? proposedCopy.acceptAll : edited ? es.chat.acceptEdited : es.chat.accept;
  const accept = async () => {
    const failed = await doing.apply(card, edited ?? card.items.map(() => null));
    if (!failed) onEdited(null);
    return failed;
  };
  return (
    <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 6, marginTop: 10 }}>
      <WaitButton small label={label} doing={label} disabled={doing.busy} work={accept} testID={`change-accept-${card.id}`} />
      {edited ? (
        <Pill label={es.chat.cancel} variant="secondary" onPress={() => onEdited(null)} testID={`change-cancel-${card.id}`} />
      ) : texts.some((text) => text !== null) ? (
        <Pill label={es.chat.edit} variant="secondary" disabled={doing.busy} onPress={() => onEdited(texts)} testID={`change-edit-${card.id}`} />
      ) : null}
      <WaitButton small label={es.chat.reject} doing={es.chat.reject} variant="secondary" disabled={doing.busy} work={() => doing.reject(card)} testID={`change-reject-${card.id}`} />
    </View>
  );
}

/** What was decided, and «Deshacer» while the Mac can still take it back. */
function Decided({ card, doing }: { card: ChangeCard; doing: CardDoing }) {
  const p = usePalette();
  const taken = card.items.filter((item) => item.status === 'accepted');
  const said = !taken.length ? es.chat.rejectedNothing : taken.every((item) => ofRoots(item.change)) ? es.chat.appliedRoot : es.chat.accepted;
  return (
    <View style={{ marginTop: 8, gap: 6, alignItems: 'flex-start' }}>
      <Text testID={`change-outcome-${card.id}`} style={{ fontSize: 13, color: p.ink3 }}>{said}</Text>
      {doing.undoable.has(card.id) ? (
        <WaitButton small label={es.chat.undo} doing={es.chat.undo} variant="secondary" disabled={doing.busy} work={() => doing.undo(card)} testID={`change-undo-${card.id}`} />
      ) : null}
    </View>
  );
}

export function Changes({ card, doing }: { card: ChangeCard; doing: CardDoing }) {
  const p = usePalette();
  const [edited, setEdited] = useState<Edited>(null);
  const many = card.items.length > 1;
  const write = (index: number, text: string) => setEdited((texts) => texts?.map((one, at) => (at === index ? text : one)) ?? null);
  return (
    <View testID={`changes-${card.id}`} style={{ padding: 12, paddingHorizontal: 14, marginBottom: 8, borderRadius: 12, backgroundColor: p.raised, boxShadow: `0 0 0 1px ${p.line}` }}>
      <Text style={{ fontSize: 13, fontWeight: '600', color: p.ink3 }}>{many ? fill(proposedCopy.headingMany, { count: String(card.items.length) }) : proposedCopy.heading}</Text>
      {card.items.map((item, index) => (
        <Line key={index} item={item} index={index} many={many} text={edited?.[index]} onText={(text) => write(index, text)} />
      ))}
      {card.items.some((item) => item.status === 'open') ? <Actions card={card} edited={edited} onEdited={setEdited} doing={doing} /> : <Decided card={card} doing={doing} />}
    </View>
  );
}
