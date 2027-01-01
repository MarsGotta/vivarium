// A discovery the close proposes (E172): who finds out, from which part, and the sentence that shows it. «Editar» changes who, how
// much and where before accepting; nothing counts until then. The rules and the words are the Mac's.
import { useState } from 'react';
import { Text, View } from 'react-native';
import type { CloseProposal, Discoveries } from '@engine/bindings';
import { discoveries as copy } from '@ui/copy/discoveries';
import { es } from '@ui/copy/es';
import { heading, inPart, parsed, proposed, type Left } from '@ui/rules/review/close-found';
import { READER } from '@ui/rules/story/discoveries';

import { Chips } from '../story/discoveries/bits';
import { useSpace } from '../../space/space-context';
import { useEngine } from '../../space/use-fresh';
import type { Work } from '../../platform/use-wait';
import { usePalette } from '../../theme/palette';
import { prose } from '../../ui/kit';
import { Seg } from '../../ui/page-parts';
import { WaitButton } from '../../ui/waits';
import { Pill } from '../../ui/pill';
import { Reject } from './close-parts';

export interface FoundRowProps {
  readonly proposal: CloseProposal;
  readonly work: string;
  /** The part that is closing. */
  readonly closing: string;
  readonly first: boolean;
  readonly saving: boolean;
  readonly onAccept: (edited: string | null) => Promise<void>;
  readonly onReject: (reason: string | null) => Promise<boolean>;
}

/** «Editar»: the pieces of the panel, inside the card. */
function Editor({ left, read, closing, onLeft }: { left: Left; read: Discoveries; closing: string; onLeft: (left: Left) => void }) {
  const people = [{ id: READER, name: copy.reader }, ...(read.readerOnly ? [] : read.people)];
  const parts = read.parts.map((one) => ({ id: one.id, name: one.label }));
  return (
    <View testID="found-editor" style={{ gap: 8 }}>
      <Chips chips={people} on={left.who} onPick={(who) => onLeft({ ...left, who: who ?? READER })} label={copy.addWho} testID="found-who" />
      <Seg
        options={[{ value: 'suspects' as const, label: copy.suspectsIt }, { value: 'knows' as const, label: copy.knowsIt }]}
        value={left.knows ? 'knows' : 'suspects'}
        onChange={(value) => onLeft({ ...left, knows: value === 'knows' })}
        label={copy.turn}
        testID="found-how"
      />
      <Chips chips={parts} on={left.part} onPick={(id) => onLeft(inPart(left, read, closing, read.parts.findIndex((one) => one.id === id)))} label={copy.addWhere} testID="found-part" />
    </View>
  );
}

export function FoundRow({ proposal, work, closing, first, saving, onAccept, onReject }: FoundRowProps) {
  const p = usePalette();
  const { space } = useSpace();
  const [editing, setEditing] = useState(false);
  const [rejecting, setRejecting] = useState(false);
  const [mine, setMine] = useState<Left | null>(null);
  const read = useEngine<Discoveries | null>(() => {
    try {
      return space ? (JSON.parse(space.discoveries(work)) as Discoveries) : null;
    } catch {
      return null;
    }
  }, [space, work], [proposal.status]);
  const came = read && proposal.found ? proposed(proposal.found, read, closing) : null;
  const left = mine ?? parsed(proposal.edited) ?? came;
  const told = heading(proposal, read, left, (part) => read?.parts.find((one) => one.id === (part ?? closing))?.label ?? '');
  if (!told) return null;
  const decided = proposal.status !== 'pending';
  const accept: Work = async () => {
    const written = mine ? JSON.stringify(mine) : null;
    await onAccept(written && written !== JSON.stringify(came) ? written : null);
  };
  return (
    <View testID={`proposal-${proposal.id}`} style={{ borderTopWidth: first ? 0 : 1, borderTopColor: p.line, paddingVertical: 12, paddingHorizontal: 16, gap: 6 }}>
      <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{told.head}</Text>
      <Text style={{ fontSize: 17, lineHeight: 22, color: p.ink }}>
        <Text style={{ fontWeight: '600' }}>{told.who}</Text>
        {` ${told.since}`}
      </Text>
      {told.quote ? <Text style={[prose(false), { fontSize: 16, lineHeight: 23, color: p.ink2 }]}>{`«${told.quote}»`}</Text> : null}
      {editing && !decided && read && left ? <Editor left={left} read={read} closing={closing} onLeft={setMine} /> : null}
      {decided ? (
        <Text style={{ fontSize: 14, fontWeight: '500', color: proposal.status === 'accepted' ? p.moss : p.ink3 }}>
          {proposal.status === 'accepted' ? es.cycleClose.accepted : es.cycleClose.rejected}
        </Text>
      ) : (
        <View style={{ flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', gap: 8 }}>
          {came && !editing ? <Pill testID={`edit-${proposal.id}`} label={es.cycleClose.edit} variant="quiet" onPress={() => setEditing(true)} /> : null}
          <WaitButton small label={es.cycleClose.accept} doing={es.cycleClose.accept} disabled={saving} work={accept} testID={`accept-${proposal.id}`} />
          {editing ? (
            <Pill
              testID={`cancel-${proposal.id}`}
              label={es.cycleClose.cancel}
              variant="quiet"
              onPress={() => {
                setEditing(false);
                setMine(null);
              }}
            />
          ) : (
            <Pill testID={`reject-${proposal.id}`} label={es.cycleClose.reject} variant="quiet" onPress={() => setRejecting(true)} />
          )}
        </View>
      )}
      {rejecting && !decided ? <Reject id={proposal.id} saving={saving} onReject={onReject} onCancel={() => setRejecting(false)} /> : null}
    </View>
  );
}
