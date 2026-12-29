// P7 Chat: the conversation with the Mac's editorial team, as the board draws it. Her words are green bubbles on the right, the team's
// answer a raised bubble on the left, and each proposal a card that says what it would change and shows the exact text the Mac will
// write: «Aplicar» asks the Mac to write it, «Descartar» sets it aside (with a reason if she gives one). What she asks while the Mac is
// away waits under the conversation with its state. Without a Mac the chat says so in one line and keeps what she writes.
import { createContext, useContext, useEffect, useRef, useState } from 'react';
import { Pressable, Text, TextInput, View } from 'react-native';
import type { Conversation, SearchResult } from '@engine/bindings';

import { useAi } from '../lib/ai-context';
import { useLaunchStep } from '../lib/launch-step';
import { queueState, standingLine, turnView, type ProposalView, type Standing, type TurnView } from '../model/ai';
import { ai as words, talks } from '../model/copy';
import type { Work } from '../lib/use-wait';
import type { Outcome } from '../model/waits';
import { usePalette } from '../theme/palette';
import { es } from '@ui/copy/es';
import { ActionMenu, type Action } from '../ui/action-menu';
import { IconButton, prose } from '../ui/kit';
import { Icon } from '../ui/Icon';
import { Lines } from '../ui/skeletons';
import { AnswerWait, WaitButton, WaitIcon } from '../ui/waits';
import { Changes } from './changes';
import { Pill } from './comments';
import type { ChatList } from './chat-place';
import type { ChatController, Quoted } from './use-chat';
import { List } from './talk-list';
import { useTalkActions } from './talk-actions';
import { useHeldText } from '../lib/held-text';
import { useFound } from '../search/found';
import { SearchStrip } from '../search/strip';

/** The whole screen draws the conversation as the desktop's window does: hers on a quiet ground at the right, the answer as prose. */
const Wide = createContext(false);

function Bubble({ mine, children, dimmed, testID }: { mine?: boolean; children: React.ReactNode; dimmed?: boolean; testID?: string }) {
  const p = usePalette();
  if (useContext(Wide)) {
    return (
      <View
        testID={testID}
        style={{
          marginBottom: 16,
          opacity: dimmed ? 0.7 : 1,
          ...(mine ? { alignSelf: 'flex-end', maxWidth: '78%', paddingVertical: 10, paddingHorizontal: 14, borderRadius: 14, borderBottomRightRadius: 4, backgroundColor: p.sunk } : null),
        }}
      >
        {children}
      </View>
    );
  }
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
function Proposal({ view, busy, onApply, onSetAside }: { view: ProposalView; busy: boolean; onApply: Work; onSetAside: (reason: string | null) => Promise<Outcome> }) {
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
            <WaitButton small label={words.setAside} doing={words.setAside} variant="secondary" disabled={busy} work={() => onSetAside(reason)} testID={`proposal-confirm-${view.id}`} />
            <Pill label="Cancelar" variant="quiet" onPress={() => setReasoning(false)} />
          </View>
        </View>
      ) : (
        <View style={{ flexDirection: 'row', gap: 6, marginTop: 10 }}>
          <WaitButton small label={words.applyWord} doing={words.applyWord} disabled={busy} work={onApply} testID={`proposal-apply-${view.id}`} />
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

/** The message of a turn a result of the search is in: her question, or the answer. */
const saidBy = (turn: string, hers: boolean) => (result: SearchResult): boolean =>
  result.at.kind === 'message' && result.at.turnId === turn && (result.at.speaker.kind === 'author') === hers;

function Turn({ view, deciding, ctl, list }: { view: TurnView; deciding: string | null; ctl: ChatController; list?: ChatList | undefined }) {
  const p = usePalette();
  const whole = useContext(Wide);
  const mine = whole ? p.ink : p.onAccent;
  const read = whole ? view.hasRead ?? view.reading : view.reading;
  const question = useFound(view.question, saidBy(view.id, true), !whole);
  const answer = useFound(view.answer ?? '', saidBy(view.id, false));
  return (
    <View testID={`turn-${view.id}`} onLayout={list ? (event) => list.laid(view.id, event.nativeEvent.layout.y) : undefined}>
      <Bubble mine>
        {view.quote ? <Text style={[prose(false), { marginBottom: 4, fontSize: 14, lineHeight: 20, color: mine, opacity: 0.85 }]}>{`«${view.quote}»`}</Text> : null}
        <Text style={{ fontSize: 15, lineHeight: 21, color: mine }}>{question}</Text>
      </Bubble>
      {read && (view.answer || !view.thinking) ? <Text style={{ marginBottom: 6, fontSize: 13, color: p.ink3 }}>{read}</Text> : null}
      {view.answer ? (
        <Bubble testID={`answer-${view.id}`}>
          <Text style={{ fontSize: 15, lineHeight: 21, color: p.ink }}>{answer}</Text>
        </Bubble>
      ) : view.thinking ? (
        // Each answer of the Mac about the run says that it is still at it.
        <AnswerWait
          who={es.waits.mac}
          title={view.reading ?? words.thinkingLine}
          beat={ctl.current}
          onStop={ctl.stop}
          onGoOn={() => ctl.pick(ctl.current)}
          testID="chat-thinking"
          style={{ marginBottom: 12 }}
        >
          <Lines widths={['94%', '100%', '58%']} />
        </AnswerWait>
      ) : null}
      <Places view={view} />
      {view.note ? <Text style={{ marginBottom: 8, fontSize: 13, color: p.ink3 }}>{view.note}</Text> : null}
      {view.proposals.map((proposal) => (
        <Proposal
          key={proposal.id}
          view={proposal}
          busy={deciding !== null}
          onApply={() => ctl.decide(proposal, 'apply')}
          onSetAside={(reason) => ctl.decide(proposal, { reject: reason })}
        />
      ))}
      {view.cards.map((card) => (
        <Changes key={card.id} card={card} doing={ctl.cards} />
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
interface ComposerProps {
  readonly hold: string;
  readonly initial: string;
  readonly quoted: Quoted | null;
  readonly onClear: () => void;
  readonly onSend: (text: string) => void;
  readonly running: boolean;
  readonly onStop: Work;
  readonly onDraft?: (() => void) | undefined;
  readonly standing: Standing;
  /** «En: 8 (III)»: what her question is about. */
  readonly chip: string | null;
}

/** «En: …», over what she writes: inside the box on the whole screen, over the pill in the panel. */
function Chip({ children }: { children: string }) {
  const p = usePalette();
  return (
    <Text testID="chat-chip" style={{ alignSelf: 'flex-start', paddingHorizontal: 6, paddingVertical: 2, borderRadius: 4, overflow: 'hidden', fontSize: 12, color: p.mossInk, backgroundColor: p.mossTint }}>{children}</Text>
  );
}

interface FieldProps {
  readonly input: React.RefObject<React.ComponentRef<typeof TextInput> | null>;
  readonly text: string;
  readonly onText: (text: string) => void;
  readonly quoted: boolean;
  readonly running: boolean;
  readonly onStop: Work;
  readonly onSend: () => void;
}

/** `.vm-input`: the pill of the panel and the iPhone, with the keyboard's own dictation behind the microphone. */
function PillField({ input, text, onText, quoted, running, onStop, onSend }: FieldProps) {
  const p = usePalette();
  const ready = text.trim() !== '';
  return (
    <View style={{ flexDirection: 'row', alignItems: 'center', gap: 6, minHeight: 44, paddingLeft: 16, paddingRight: 6, borderRadius: 22, backgroundColor: p.raised, boxShadow: `0 0 0 1px ${p.line2}` }}>
      <TextInput
        ref={input}
        testID="chat-input"
        accessibilityLabel={words.chatPlaceholder}
        placeholder={quoted ? words.askSelection : words.chatPlaceholder}
        placeholderTextColor={p.ink3}
        value={text}
        onChangeText={onText}
        multiline
        style={{ flex: 1, maxHeight: 110, paddingVertical: 10, fontSize: 16, color: p.ink }}
      />
      {running ? (
        <WaitIcon name="square" size={18} color={p.moss} label={words.stop} work={onStop} testID="chat-stop" />
      ) : ready ? (
        <Pressable
          testID="chat-send"
          accessibilityRole="button"
          accessibilityLabel={words.send}
          onPress={onSend}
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
  );
}

/** `.cv-in`: the box of the whole screen (iPadChatPantalla): what it is about, her words, and under them who answers and how to send. */
function Box({ input, text, onText, quoted, running, onStop, onSend, chip }: FieldProps & { chip: string | null }) {
  const p = usePalette();
  const { who } = useAi();
  const ready = text.trim() !== '';
  return (
    <View testID="chat-box" style={{ gap: 8, paddingTop: 12, paddingBottom: 4, paddingHorizontal: 12, borderRadius: 14, borderWidth: 1, borderColor: p.line2, backgroundColor: p.raised }}>
      {chip ? <Chip>{chip}</Chip> : null}
      <TextInput
        ref={input}
        testID="chat-input"
        accessibilityLabel={es.chat.message}
        placeholder={quoted ? es.chat.askSelection : es.chat.placeholder}
        placeholderTextColor={p.ink3}
        value={text}
        onChangeText={onText}
        multiline
        style={{ minHeight: 44, maxHeight: 130, padding: 0, fontSize: 15, lineHeight: 22, color: p.ink }}
      />
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: 4 }}>
        <Text testID="chat-who" style={{ flex: 1, paddingLeft: 4, fontSize: 13, fontWeight: '600', color: p.ink2 }}>{who}</Text>
        <Pressable testID="chat-dictate" accessibilityRole="button" accessibilityLabel={words.dictate} onPress={() => input.current?.focus()} style={{ width: 44, height: 44, alignItems: 'center', justifyContent: 'center' }}>
          <Icon name="mic" size={18} color={p.ink2} />
        </Pressable>
        {running ? (
          <WaitIcon name="square" size={18} color={p.moss} label={words.stop} work={onStop} testID="chat-stop" />
        ) : (
          <Pressable testID="chat-send" accessibilityRole="button" accessibilityLabel={words.send} accessibilityState={{ disabled: !ready }} disabled={!ready} onPress={onSend} style={{ width: 44, height: 44, alignItems: 'center', justifyContent: 'center' }}>
            <View style={{ width: 32, height: 32, borderRadius: 9, alignItems: 'center', justifyContent: 'center', backgroundColor: p.ink, opacity: ready ? 1 : 0.4 }}>
              <Icon name="arrow-up" size={18} color={p.paper} />
            </View>
          </Pressable>
        )}
      </View>
    </View>
  );
}

function Composer({ hold, initial, quoted, onClear, onSend, running, onStop, onDraft, standing, chip }: ComposerProps) {
  const p = usePalette();
  // Held outside the field: the iPhone's sheet and the iPad's column are two views, and a window that changes width draws the other one.
  const [text, setText] = useHeldText(hold, initial);
  const input = useRef<React.ComponentRef<typeof TextInput>>(null);
  const whole = useContext(Wide);
  const send = () => {
    onSend(text);
    setText('');
  };
  const field: FieldProps = { input, text, onText: setText, quoted: quoted !== null, running, onStop, onSend: send };
  return (
    <View style={{ paddingTop: 8 }}>
      {chip && !whole ? <View style={{ marginBottom: 6 }}><Chip>{chip}</Chip></View> : null}
      {quoted ? (
        <View testID="chat-quote" style={{ flexDirection: 'row', alignItems: 'center', gap: 8, marginBottom: 6, paddingLeft: 10, borderLeftWidth: 3, borderLeftColor: p.hilo[1] }}>
          <Text numberOfLines={2} style={[prose(false), { flex: 1, fontSize: 14, lineHeight: 20, color: p.ink2 }]}>{quoted.quote}</Text>
          <Pressable accessibilityRole="button" accessibilityLabel="Quitar el fragmento" hitSlop={8} onPress={onClear}>
            <Icon name="x" size={16} color={p.ink3} />
          </Pressable>
        </View>
      ) : null}
      {whole ? <Box {...field} chip={chip} /> : <PillField {...field} />}
      {standing === 'ready' && onDraft ? (
        <Pressable testID="chat-draft" accessibilityRole="button" accessibilityLabel={words.askDraft} onPress={onDraft} hitSlop={6} style={{ alignSelf: 'flex-start', minHeight: 36, justifyContent: 'center' }}>
          <Text style={{ fontSize: 14, color: p.moss }}>{words.askDraft}</Text>
        </Pressable>
      ) : null}
    </View>
  );
}

/** No conversation here, which until the Mac has said it is not known. */
function NoTurns({ asking }: { asking: boolean }) {
  const p = usePalette();
  if (!asking) return <Text style={{ marginBottom: 12, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{words.empty}</Text>;
  return (
    <AnswerWait who={es.waits.mac} title={es.waits.askingMac} testID="chat-asking" style={{ marginBottom: 12 }}>
      <Lines widths={['100%', '72%']} />
    </AnswerWait>
  );
}

/** The name of the conversation, which opens the others, and its ⋯ (iPhoneGuardarNota). */
function TalkHead({ conversation, own, onOthers }: { conversation: Conversation | null; own: readonly Action[]; onOthers: () => void }) {
  const p = usePalette();
  const [at, setAt] = useState<{ x: number; y: number } | null>(null);
  useLaunchStep('talk-menu', () => setAt({ x: 1000, y: 180 }), conversation !== null);
  useLaunchStep('talk-others', onOthers, conversation !== null);
  const actions: Action[] = [{ label: talks.others, icon: 'messages-square', onPress: onOthers, testID: 'talk-others' }, ...own];
  return (
    <View style={{ flexDirection: 'row', alignItems: 'center', marginBottom: 8 }}>
      <Pressable testID="talk-name" accessibilityRole="button" accessibilityLabel={`${conversation?.title ?? es.chat.newTitle}, ${talks.others}`} onPress={onOthers} style={{ flexShrink: 1, minHeight: 44, flexDirection: 'row', alignItems: 'center', gap: 6 }}>
        <Text numberOfLines={1} style={{ flexShrink: 1, fontSize: 15, fontWeight: '600', color: p.ink }}>{conversation?.title ?? es.chat.newTitle}</Text>
        <Icon name="chevron-down" size={16} color={p.ink3} />
      </Pressable>
      <View style={{ flex: 1 }} />
      {conversation ? <IconButton name="ellipsis" label={es.voice.more} color={p.ink2} onPress={() => setAt({ x: 1000, y: 180 })} testID="talk-more" /> : null}
      {at ? <ActionMenu at={at} wide={340} actions={actions} onClose={() => setAt(null)} testID="talk-menu" /> : null}
    </View>
  );
}

/** The chat's body: the line about the Mac, the conversation, what waits, and the place to write. */
/** `onDraft` is left out where no part is open to write a draft in (a root's page). */
/** `hold` names where the chat is open (the part, or a root's page), so what she has not sent yet is kept for that place. */
export function ChatBody({ chat, quoted, onClearQuote, onDraft, prefill, hold = '', list, wide = false, chip = null, onSearch }: { chat: ChatController; quoted: Quoted | null; onClearQuote: () => void; onDraft?: () => void; prefill?: string | null; hold?: string; list?: ChatList | undefined; wide?: boolean; /** «En: 8 (III)»: what her question is about, over the place she writes in. */ chip?: string | null; /** «Buscar en toda la obra», from the list of conversations. */ onSearch?: ((words?: string) => void) | undefined }) {
  const p = usePalette();
  const line = standingLine(chat.standing);
  const conversation: Conversation | null = chat.current;
  const turns = conversation ? conversation.turns.map(turnView) : [];
  const { queue } = useAi();
  const nothing = turns.length === 0 && !queue.some((item) => item.kind === 'chat');
  const own = useTalkActions(chat);
  const [others, setOthers] = useState(false);
  useLaunchStep('talk-keep', () => chat.current && void own.keep(chat.current).onPress(), chat.current !== null && !wide);
  // `load` is another one when the place she is in changes. A conversation started here joins the others once its answer is in.
  const { load, running } = chat;
  useEffect(() => {
    void load();
  }, [load, running]);
  if (others) return <List full chat={chat} onFold={() => setOthers(false)} onPicked={() => setOthers(false)} onSearch={onSearch} />;
  return (
    <Wide.Provider value={wide}>
    <View testID="chat-body" style={{ flexGrow: 1, justifyContent: 'space-between' }}>
      <View>
        {!wide && (conversation || chat.conversations.length > 0) ? <TalkHead conversation={conversation} own={conversation ? own.actions(conversation) : []} onOthers={() => setOthers(true)} /> : null}
        <SearchStrip here={(result) => result.place.area === 'conversations' && result.place.conversationId === conversation?.id} />
        {line ? (
          <Text testID="chat-standing" accessibilityLiveRegion="polite" style={{ marginBottom: 12, fontSize: 14, lineHeight: 20, color: p.ink2 }}>{line}</Text>
        ) : null}
        {chat.lost && conversation && chat.running ? <Text style={{ marginBottom: 10, fontSize: 13, color: p.ink3 }}>{words.away}</Text> : null}
        {nothing ? <NoTurns asking={chat.asking && chat.standing === 'ready'} /> : null}
        {turns.map((turn) => (
          <Turn key={turn.id} view={turn} deciding={chat.deciding} ctl={chat} list={list} />
        ))}
        <Waiting chat={chat} />
        {chat.trouble ? <Text testID="chat-trouble" accessibilityLiveRegion="polite" style={{ marginBottom: 8, fontSize: 13, color: p.warn }}>{chat.trouble}</Text> : null}
      </View>
      <View>
      {own.strip}
      {own.dialogs}
      <Composer
        key={prefill ?? 'free'}
        hold={`chat:${hold}:${prefill ?? ''}`}
        initial={prefill ?? ''}
        quoted={quoted}
        onClear={onClearQuote}
        running={chat.running}
        onStop={chat.stop}
        onSend={(text) => void chat.send(text, quoted)}
        onDraft={onDraft}
        standing={chat.standing}
        chip={chip}
      />
      </View>
    </View>
    </Wide.Provider>
  );
}
