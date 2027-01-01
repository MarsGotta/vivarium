// A proposal of a close: what her voice says now, what it would say and the passages that explain it. Nothing changes until she decides,
// and the decision is the close's own, taken by the Mac.
import { useState } from 'react';
import { Pressable, Text, TextInput, View } from 'react-native';
import type { CloseDecision, VoicePending, VoiceQuote } from '@engine/bindings';
import { agree, es, fill } from '@ui/copy/es';
import { markdownLine } from '@ui/rules/markdown';
import { voiceExample } from '@ui/rules/voice/voice';

import { closeAway } from '../review/close-model';
import type { Standing } from '../team/ai';
import { usePalette } from '../../theme/palette';
import { Btn, prose } from '../../ui/kit';
import { card, Label } from './trait';
import { ByFirstLine } from '../../ui/first-line';

const copy = es.voice.proposal;

export type Reason = 'notMe' | 'onlyHere' | 'none';

function where(item: VoicePending): string {
  const article = agree({ masculine: 'el', feminine: 'la' }, item.level.gender);
  return fill(es.voice.pending.where, { article, noun: item.level.noun, number: item.number === null ? '' : String(item.number) }).trim();
}

function why(item: VoicePending): string | null {
  const { evidence } = item;
  if (!evidence) return null;
  const values = { accepted: String(evidence.accepted), decided: String(evidence.decided), where: where(item) };
  return fill(item.cut ? copy.short : es.voice.pending.evidence, values);
}

/** «1 propuesta del último cierre», with what the first one says. */
export function ProposalCard({ items, onOpen }: { items: readonly VoicePending[]; onOpen: () => void }) {
  const p = usePalette();
  const first = items[0];
  if (!first) return null;
  const title = items.length === 1 ? es.voice.pending.one : fill(es.voice.pending.many, { n: String(items.length) });
  return (
    <Pressable accessibilityRole="button" onPress={onOpen} testID="voice-proposal-card" style={[card(p), { marginBottom: 12, flexDirection: 'row', gap: 10 }]}>
      <View style={{ flex: 1 }}>
        <Text style={{ fontSize: 15, fontWeight: '600', color: p.mossInk }}>{title}</Text>
        <Text numberOfLines={2} style={{ marginTop: 2, fontSize: 13, lineHeight: 18, color: p.ink2 }}>{markdownLine(first.text)}</Text>
      </View>
      <Text style={{ alignSelf: 'center', fontSize: 13, color: p.moss }}>{copy.see}</Text>
    </Pressable>
  );
}

function Quote({ quote, place }: { quote: VoiceQuote; place: string }) {
  const p = usePalette();
  const parts = voiceExample(quote.quote, quote.cut);
  return (
    <View style={{ marginBottom: 8, padding: 12, borderRadius: 12, backgroundColor: p.mossWash }}>
      <Text style={[prose(false), { fontSize: 15, lineHeight: 22, color: p.ink }]}>
        {parts.before}
        {parts.cut ? <Text style={{ textDecorationLine: 'line-through', color: p.ink3 }}>{parts.cut}</Text> : null}
        {parts.after}
      </Text>
      <Text style={{ marginTop: 2, fontSize: 13, color: p.ink3 }}>{place}</Text>
    </View>
  );
}

function Would({ item, editing, edited, onEdit }: { item: VoicePending; editing: boolean; edited: { name: string; how: string }; onEdit: (next: { name: string; how: string }) => void }) {
  const p = usePalette();
  const input = [prose(false), { fontSize: 16, lineHeight: 23, color: p.ink, padding: 8, borderRadius: 8, backgroundColor: p.sunk }];
  return (
    <>
      <Label>{item.toward === 'current' ? copy.wouldSay : copy.toGap}</Label>
      <View style={[card(p), { gap: 8, boxShadow: `0 0 0 1px ${p.mossLine}` }]}>
        {editing ? (
          <>
            <TextInput testID="proposal-name" accessibilityLabel={copy.nameLabel} value={edited.name} onChangeText={(name) => onEdit({ ...edited, name })} multiline style={input} />
            {item.toward === 'current' ? (
              <TextInput testID="proposal-how" accessibilityLabel={copy.howLabel} value={edited.how} onChangeText={(how) => onEdit({ ...edited, how })} multiline style={[input, { minHeight: 80, textAlignVertical: 'top' }]} />
            ) : null}
          </>
        ) : (
          <>
            <Text style={{ fontSize: 16, fontWeight: '600', color: p.ink }}>{markdownLine(item.text)}</Text>
            {item.how ? <Text style={[prose(false), { fontSize: 15, lineHeight: 22, color: p.ink2 }]}>{markdownLine(item.how)}</Text> : null}
          </>
        )}
      </View>
    </>
  );
}

function Reasons({ item, onReject, onBack, busy }: { item: VoicePending; onReject: (reason: Reason) => void; onBack: () => void; busy: boolean }) {
  const p = usePalette();
  const [reason, setReason] = useState<Reason>('none');
  const options: { value: Reason; label: string; hint?: string }[] = [
    { value: 'notMe', label: copy.notMe, hint: copy.notMeHint },
    { value: 'onlyHere', label: fill(copy.onlyHere, { noun: item.level.noun }), hint: copy.onlyHereHint },
    { value: 'none', label: copy.noReason },
  ];
  return (
    <View accessibilityRole="radiogroup" accessibilityLabel={copy.whyNot} style={{ marginTop: 16, gap: 4 }}>
      <Label>{copy.whyNot}</Label>
      {options.map((option) => (
        <Pressable key={option.value} testID={`reason-${option.value}`} accessibilityRole="radio" accessibilityState={{ checked: reason === option.value }} onPress={() => setReason(option.value)} style={{ minHeight: 48, flexDirection: 'row', alignItems: 'center', gap: 12 }}>
          <ByFirstLine line={22}>
            <View style={{ width: 20, height: 20, borderRadius: 10, borderWidth: reason === option.value ? 6 : 1.5, borderColor: reason === option.value ? p.moss : p.line2 }} />
          </ByFirstLine>
          <View style={{ flex: 1 }}>
            <Text style={{ fontSize: 15, color: p.ink }}>{option.label}</Text>
            {option.hint ? <Text style={{ fontSize: 13, color: p.ink3 }}>{option.hint}</Text> : null}
          </View>
        </Pressable>
      ))}
      <View style={{ flexDirection: 'row', gap: 8, marginTop: 8 }}>
        <Btn small variant="secondary" label={copy.reject} disabled={busy} onPress={() => onReject(reason)} testID="proposal-reject-confirm" />
        <Btn small variant="quiet" label={copy.back} onPress={onBack} />
      </View>
    </View>
  );
}

export interface ProposalPageProps {
  readonly item: VoicePending;
  readonly standing: Standing;
  readonly busy: boolean;
  readonly failed: boolean;
  readonly onDecide: (choice: CloseDecision, notMe: boolean) => void;
}

export function ProposalPage({ item, standing, busy, failed, onDecide }: ProposalPageProps) {
  const p = usePalette();
  const [editing, setEditing] = useState(false);
  const [rejecting, setRejecting] = useState(false);
  const [edited, setEdited] = useState({ name: item.text, how: item.how ?? '' });
  const away = closeAway(standing);
  const off = busy || away !== null;
  const reason = why(item);
  const accept = () => {
    const written = editing ? [edited.name.trim() || item.text, edited.how.trim()].join('\n').trim() : null;
    onDecide({ kind: 'accept', edited: written }, false);
  };
  const reject = (chosen: Reason) =>
    onDecide({ kind: 'reject', reason: chosen === 'onlyHere' ? fill(copy.onlyHere, { noun: item.level.noun }) : null }, chosen === 'notMe');
  return (
    <View testID="voice-proposal">
      <Text style={{ marginHorizontal: 4, fontSize: 13, color: p.ink3 }}>{fill(copy.from, { agent: item.agent ?? es.voice.title, where: where(item) })}</Text>
      <Text accessibilityRole="header" style={[prose(true, 24), { marginHorizontal: 4, marginTop: 4, fontSize: 24, color: p.ink }]}>{item.replaces ? copy.changed : copy.one}</Text>
      {item.towardDeclared ? <Text style={{ marginHorizontal: 4, marginTop: 4, fontSize: 14, color: p.ink2 }}>{copy.toward}</Text> : null}
      {item.replaces ? (
        <>
          <Label>{copy.says}</Label>
          <View style={card(p)}>
            <Text style={{ fontSize: 16, fontWeight: '600', color: p.ink }}>{markdownLine(item.replaces)}</Text>
            <Text style={[prose(false), { fontSize: 15, lineHeight: 22, color: p.ink2 }]}>{markdownLine(item.replacedHow)}</Text>
          </View>
        </>
      ) : null}
      <Would item={item} editing={editing} edited={edited} onEdit={setEdited} />
      <Label>{copy.why}</Label>
      {reason ? <Text style={{ marginHorizontal: 4, marginBottom: 8, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{reason}</Text> : null}
      {item.quotes.map((quote, at) => (
        <Quote key={at} quote={quote} place={item.place} />
      ))}
      {away ? <Text testID="proposal-away" style={{ marginTop: 12, fontSize: 14, color: p.ink3 }}>{away}</Text> : null}
      {failed ? <Text testID="proposal-failed" accessibilityLiveRegion="polite" style={{ marginTop: 12, fontSize: 14, color: p.ink }}>{es.voice.pending.failed}</Text> : null}
      {rejecting ? (
        <Reasons item={item} busy={off} onReject={reject} onBack={() => setRejecting(false)} />
      ) : (
        <View style={{ marginTop: 16, gap: 8 }}>
          <Btn wide label={copy.accept} disabled={off} onPress={accept} testID="proposal-accept" />
          {editing ? null : <Btn wide variant="secondary" label={copy.edit} disabled={off} onPress={() => setEditing(true)} testID="proposal-edit" />}
          <Btn wide variant="quiet" label={copy.reject} disabled={off} onPress={() => setRejecting(true)} testID="proposal-reject" />
          <Text style={{ textAlign: 'center', fontSize: 13, color: p.ink3 }}>{copy.note}</Text>
        </View>
      )}
    </View>
  );
}
