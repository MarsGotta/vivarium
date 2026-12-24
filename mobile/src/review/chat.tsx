// P7 Chat: the conversation with the Mac's editorial team, as the board draws it. Her words are green bubbles on the right, the team's
// answer a raised bubble on the left, and each proposal a card that says what it would change and shows the exact text the Mac will
// write: «Aplicar» asks the Mac to write it, «Descartar» sets it aside (with a reason if she gives one). What she asks while the Mac is
// away waits under the conversation with its state. Without a Mac the chat says so in one line and keeps what she writes.
import { useEffect, useRef, useState } from 'react';
import { Pressable, Text, TextInput, View } from 'react-native';
import type { Conversation } from '@engine/bindings';

import { useAi } from '../lib/ai-context';
import { queueState, standingLine, turnView, type ProposalView, type Standing, type TurnView } from '../model/ai';
import { ai as words } from '../model/copy';
import { usePalette } from '../theme/palette';
import { es } from '@ui/copy/es';
import { prose } from '../ui/kit';
import { Icon } from '../ui/Icon';
import { Pill } from './comments';
import type { ChatController, Quoted } from './use-chat';
import { useHeldText } from '../lib/held-text';

function Bubble({ mine, children, dimmed, testID }: { mine?: boolean; children: React.ReactNode; dimmed?: boolean; testID?: string }) {
  const p = usePalette();
  return (
    <View
      testID={testID}
      style={{
        maxWidth: '88%',
        paddingVertical: 10,
        paddingHorizontal: 14,
        borderRadius: 18,
        marginBottom: 8,
        opacity: dimmed ? 0.7 : 1,
        ...(mine
          ? { alignSelf: 'flex-end', backgroundColor: p.moss, borderBottomRightRadius: 6 }
          : { alignSelf: 'flex-start', backgroundColor: p.raised, boxShadow: `0 0 0 1px ${p.line}`, borderBottomLeftRadius: 6 }),
      }}
    >
      {children}
    </View>
  );
}

/** `.vm-prop`: a proposal. The struck words are what is there; the green ones are exactly what the Mac would write. */
function Proposal({ view, busy, onApply, onSetAside }: { view: ProposalView; busy: boolean; onApply: () => void; onSetAside: (reason: string | null) => void }) {
  const p = usePalette();
  const [reasoning, setReasoning] = useState(false);
  const [reason, setReason] = useState('');
  const open = view.state === 'open';
  return (
    <View testID={`proposal-${view.id}`} style={{ padding: 12, paddingHorizontal: 14, marginBottom: 8, borderRadius: 12, backgroundColor: p.raised, boxShadow: `0 0 0 1px ${p.line}` }}>
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
        <Icon name={view.icon} size={14} color={p.ink3} />
        <Text style={{ flexShrink: 1, fontSize: 13, fontWeight: '600', color: p.ink3 }}>{view.header}</Text>
      </View>
      <Text style={{ marginTop: 6, fontSize: 15, lineHeight: 21, color: p.ink }}>
        {view.quote ? <Text style={{ color: p.ink3, textDecorationLine: 'line-through' }}>{view.quote}</Text> : null}
        {view.quote ? ' ' : ''}
        <Text testID={`proposal-text-${view.id}`} accessibilityLabel={`${words.exact}: ${view.replacement}`} style={{ color: p.mossInk, backgroundColor: p.mossTint }}>
          {view.replacement}
        </Text>
      </Text>
      {open && view.rationale ? <Text style={{ marginTop: 6, fontSize: 14, lineHeight: 20, color: p.ink2 }}>{view.rationale}</Text> : null}
      {!open ? (
        <Text style={{ marginTop: 8, fontSize: 13, color: p.ink3 }}>{view.outcome}</Text>
      ) : reasoning ? (
        <View style={{ marginTop: 10, gap: 8 }}>
          <TextInput
            testID={`proposal-reason-${view.id}`}
            accessibilityLabel={words.reasonPlaceholder}
            placeholder={words.reasonPlaceholder}
            placeholderTextColor={p.ink3}
            value={reason}
            onChangeText={setReason}
            style={{ minHeight: 40, paddingHorizontal: 12, borderRadius: 10, backgroundColor: p.sunk, fontSize: 15, color: p.ink }}
          />
          <View style={{ flexDirection: 'row', gap: 6 }}>
            <Pill label={words.setAside} variant="secondary" disabled={busy} onPress={() => onSetAside(reason)} testID={`proposal-confirm-${view.id}`} />
            <Pill label="Cancelar" variant="quiet" onPress={() => setReasoning(false)} />
          </View>
        </View>
      ) : (
        <View style={{ flexDirection: 'row', gap: 6, marginTop: 10 }}>
          <Pill label={words.applyWord} variant="primary" disabled={busy} onPress={onApply} testID={`proposal-apply-${view.id}`} />
          <Pill label={words.setAside} variant="secondary" disabled={busy} onPress={() => setReasoning(true)} testID={`proposal-aside-${view.id}`} />
        </View>
      )}
    </View>
  );
}

/** Under an ended answer: where its quotes are, and the words Vivarium does not find in the work. */
function Places({ view }: { view: TurnView }) {
  const p = usePalette();
  return (
    <>
      {view.places.length ? (
        <View testID={`places-${view.id}`} style={{ marginBottom: 8, gap: 4 }}>
          <Text style={{ fontSize: 13, color: p.ink3 }}>{es.chat.places.found}</Text>
          {view.places.map((place, index) => (
            <Text key={index} style={{ fontSize: 14, lineHeight: 20, color: p.ink2 }}>
              <Text style={[prose(false), { fontSize: 14, lineHeight: 20, color: p.ink }]}>{`«${place.quote}»`}</Text>
              {`  ${place.label}`}
            </Text>
          ))}
        </View>
      ) : null}
      {view.missing.length ? (
        <View testID={`missing-${view.id}`} style={{ flexDirection: 'row', gap: 8, marginBottom: 8, padding: 10, borderRadius: 12, backgroundColor: p.sunk }}>
          <Icon name="circle-help" size={16} color={p.ink2} />
          <View style={{ flex: 1, gap: 4 }}>
            <Text style={{ fontSize: 14, lineHeight: 20, color: p.ink }}>{es.chat.places.missing}</Text>
            {view.missing.map((quote) => (
              <Text key={quote} style={[prose(false), { fontSize: 14, lineHeight: 20, color: p.ink }]}>{`«${quote}»`}</Text>
            ))}
          </View>
        </View>
      ) : null}
    </>
  );
}

function Turn({ view, deciding, ctl }: { view: TurnView; deciding: string | null; ctl: ChatController }) {
  const p = usePalette();
  return (
    <View testID={`turn-${view.id}`}>
      <Bubble mine>
        {view.quote ? <Text style={[prose(false), { marginBottom: 4, fontSize: 14, lineHeight: 20, color: p.onAccent, opacity: 0.85 }]}>{`«${view.quote}»`}</Text> : null}
        <Text style={{ fontSize: 15, lineHeight: 21, color: p.onAccent }}>{view.question}</Text>
      </Bubble>
      {view.reading ? <Text style={{ marginBottom: 6, fontSize: 13, color: p.ink3 }}>{view.reading}</Text> : null}
      {view.answer ? (
        <Bubble testID={`answer-${view.id}`}>
          <Text style={{ fontSize: 15, lineHeight: 21, color: p.ink }}>{view.answer}</Text>
        </Bubble>
      ) : view.thinking ? (
        <Text testID="chat-thinking" style={{ marginBottom: 8, fontSize: 14, color: p.ink3 }}>{words.thinkingLine}</Text>
      ) : null}
      <Places view={view} />
      {view.note ? <Text style={{ marginBottom: 8, fontSize: 13, color: p.ink3 }}>{view.note}</Text> : null}
      {view.proposals.map((proposal) => (
        <Proposal
          key={proposal.id}
          view={proposal}
          busy={deciding !== null}
          onApply={() => void ctl.decide(proposal, 'apply')}
          onSetAside={(reason) => void ctl.decide(proposal, { reject: reason })}
        />
      ))}
    </View>
  );
}

/** What waits for the Mac, each with its state under it. */
function Waiting({ chat }: { chat: ChatController }) {
  const p = usePalette();
  const { queue, client, refresh } = useAi();
  const mine = queue.filter((item) => item.kind === 'chat');
  if (mine.length === 0) return null;
  return (
    <View testID="chat-queue">
      {mine.map((item) => (
        <View key={item.id} testID={`queued-${item.id}`} style={{ alignItems: 'flex-end', marginBottom: 8 }}>
          <Bubble mine dimmed>
            <Text style={{ fontSize: 15, lineHeight: 21, color: p.onAccent }}>{item.text}</Text>
          </Bubble>
          <View style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
            <Icon name="clock" size={13} color={p.ink3} />
            <Text testID={`queued-state-${item.id}`} style={{ fontSize: 13, color: p.ink3 }}>{queueState(item)}</Text>
            <Pressable accessibilityRole="button" accessibilityLabel={words.discard} hitSlop={8} onPress={() => { client?.discard(item.id); refresh(); }}>
              <Text style={{ fontSize: 13, color: p.moss }}>{words.discard}</Text>
            </Pressable>
            {item.state === 'refused' ? (
              <Pressable accessibilityRole="button" accessibilityLabel={words.retry} hitSlop={8} onPress={() => { client?.askAgain(item.id); refresh(); void chat.load(); }}>
                <Text style={{ fontSize: 13, color: p.moss }}>{words.retry}</Text>
              </Pressable>
            ) : null}
          </View>
        </View>
      ))}
    </View>
  );
}

/** `.vm-input`: the pill she writes in, with the keyboard's own dictation behind the microphone. */
function Composer({ hold, initial, quoted, onClear, onSend, running, onStop, onDraft, standing }: { hold: string; initial: string; quoted: Quoted | null; onClear: () => void; onSend: (text: string) => void; running: boolean; onStop: () => void; onDraft?: () => void; standing: Standing }) {
  const p = usePalette();
  // Held outside the field: the iPhone's sheet and the iPad's column are two views, and a window that changes width draws the other one.
  const [text, setText] = useHeldText(hold, initial);
  const input = useRef<React.ComponentRef<typeof TextInput>>(null);
  const ready = text.trim() !== '';
  return (
    <View style={{ paddingTop: 8 }}>
      {quoted ? (
        <View testID="chat-quote" style={{ flexDirection: 'row', alignItems: 'center', gap: 8, marginBottom: 6, paddingLeft: 10, borderLeftWidth: 3, borderLeftColor: p.hilo[1] }}>
          <Text numberOfLines={2} style={[prose(false), { flex: 1, fontSize: 14, lineHeight: 20, color: p.ink2 }]}>{quoted.quote}</Text>
          <Pressable accessibilityRole="button" accessibilityLabel="Quitar el fragmento" hitSlop={8} onPress={onClear}>
            <Icon name="x" size={16} color={p.ink3} />
          </Pressable>
        </View>
      ) : null}
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: 6, minHeight: 44, paddingLeft: 16, paddingRight: 6, borderRadius: 22, backgroundColor: p.raised, boxShadow: `0 0 0 1px ${p.line2}` }}>
        <TextInput
          ref={input}
          testID="chat-input"
          accessibilityLabel={words.chatPlaceholder}
          placeholder={quoted ? words.askSelection : words.chatPlaceholder}
          placeholderTextColor={p.ink3}
          value={text}
          onChangeText={setText}
          multiline
          style={{ flex: 1, maxHeight: 110, paddingVertical: 10, fontSize: 16, color: p.ink }}
        />
        {running ? (
          <Pressable testID="chat-stop" accessibilityRole="button" accessibilityLabel={words.stop} onPress={onStop} style={{ width: 36, height: 36, alignItems: 'center', justifyContent: 'center' }}>
            <Icon name="square" size={18} color={p.moss} />
          </Pressable>
        ) : ready ? (
          <Pressable
            testID="chat-send"
            accessibilityRole="button"
            accessibilityLabel={words.send}
            onPress={() => {
              onSend(text);
              setText('');
            }}
            style={{ width: 36, height: 36, borderRadius: 18, alignItems: 'center', justifyContent: 'center', backgroundColor: p.moss }}
          >
            <Icon name="arrow-up" size={20} color={p.onAccent} />
          </Pressable>
        ) : (
          <Pressable testID="chat-dictate" accessibilityRole="button" accessibilityLabel={words.dictate} onPress={() => input.current?.focus()} style={{ width: 36, height: 36, alignItems: 'center', justifyContent: 'center' }}>
            <Icon name="mic" size={22} color={p.moss} />
          </Pressable>
        )}
      </View>
      {standing === 'ready' && onDraft ? (
        <Pressable testID="chat-draft" accessibilityRole="button" accessibilityLabel={words.askDraft} onPress={onDraft} hitSlop={6} style={{ alignSelf: 'flex-start', minHeight: 36, justifyContent: 'center' }}>
          <Text style={{ fontSize: 14, color: p.moss }}>{words.askDraft}</Text>
        </Pressable>
      ) : null}
    </View>
  );
}

/** The chat's body: the line about the Mac, the conversation, what waits, and the place to write. */
/** `onDraft` is left out where no part is open to write a draft in (a root's page). */
/** `hold` names where the chat is open (the part, or a root's page), so what she has not sent yet is kept for that place. */
export function ChatBody({ chat, quoted, onClearQuote, onDraft, prefill, hold = '' }: { chat: ChatController; quoted: Quoted | null; onClearQuote: () => void; onDraft?: () => void; prefill?: string | null; hold?: string }) {
  const p = usePalette();
  const line = standingLine(chat.standing);
  const conversation: Conversation | null = chat.current;
  const turns = conversation ? conversation.turns.map(turnView) : [];
  const { queue } = useAi();
  const empty = turns.length === 0 && !queue.some((item) => item.kind === 'chat');
  useEffect(() => {
    void chat.load();
  }, []); // eslint-disable-line react-hooks/exhaustive-deps
    return (
    <View testID="chat-body" style={{ flexGrow: 1, justifyContent: 'space-between' }}>
      <View>
        {line ? (
          <Text testID="chat-standing" accessibilityLiveRegion="polite" style={{ marginBottom: 12, fontSize: 14, lineHeight: 20, color: p.ink2 }}>{line}</Text>
        ) : null}
        {chat.lost && conversation && chat.running ? <Text style={{ marginBottom: 10, fontSize: 13, color: p.ink3 }}>{words.away}</Text> : null}
        {empty ? <Text style={{ marginBottom: 12, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{words.empty}</Text> : null}
        {turns.map((turn) => (
          <Turn key={turn.id} view={turn} deciding={chat.deciding} ctl={chat} />
        ))}
        <Waiting chat={chat} />
        {chat.trouble ? <Text testID="chat-trouble" accessibilityLiveRegion="polite" style={{ marginBottom: 8, fontSize: 13, color: p.warn }}>{chat.trouble}</Text> : null}
      </View>
      <Composer
        key={prefill ?? 'free'}
        hold={`chat:${hold}:${prefill ?? ''}`}
        initial={prefill ?? ''}
        quoted={quoted}
        onClear={onClearQuote}
        running={chat.running}
        onStop={() => void chat.stop()}
        onSend={(text) => void chat.send(text, quoted)}
        onDraft={onDraft}
        standing={chat.standing}
      />
    </View>
  );
}
