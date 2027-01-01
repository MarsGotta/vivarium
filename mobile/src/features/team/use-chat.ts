// The chat of the part, run by the Mac: what she writes goes to the Mac's team (through the queue when the Mac is away), the run's
// progress comes back as it is written, and each proposal waits for her decision, which the Mac's engine carries out. Nothing here
// applies model text: a decision is a request, and its result reaches this phone by a sync.
import { useCallback, useEffect, useRef, useState } from 'react';
import type { ChangeCard, Conversation } from '@engine/bindings';
import { es } from '@ui/copy/es';
import { rereads } from '@ui/rules/team/proposed-change';

import { useAi } from './ai-context';
import { storedIn } from '../../space/stored-talk';
import { useStill } from '../../platform/use-still';
import { callText, cardCall, conversationRows, decideCall, isRunning, refusalText, sendCall, undoCall, watchCall, type AiCall, type AiReply, type ProposalView } from './ai';
import { ai as words } from '../../copy/copy';
import { isConversation } from './entries';
import type { Outcome } from '../../platform/waits';
import type { CardDoing } from './changes';
import { useQueued } from './queued';
import { settled, type Quoted, type ReviewPorts } from '../../editor/part-ports';

/** Why the Mac did not do it; `stale` is what to say when the files moved on. */
function notDone(reply: AiReply, stale?: string): Outcome {
  if (reply.type !== 'refused') return { failed: words.decisionFailed };
  return { failed: reply.reason === 'stale' && stale ? stale : refusalText(reply.reason) };
}

const cardOf = (conversation: Conversation, id: string): ChangeCard | undefined =>
  conversation.turns.flatMap((turn) => turn.changes ?? []).find((card) => card.id === id);

export type ChatController = ReturnType<typeof useChat>;

/** `C` without the work it is about, each kind of it by itself. */
type InWork<C> = C extends unknown ? Omit<C, 'workId'> : never;

/** What she asks to do with one of the conversations. */
export type Managed = InWork<Extract<AiCall, { type: 'changeConversation' | 'deleteConversation' | 'restoreConversation' }>>;

/** `panel` is the app's word for where she is, which the desktop's chat tells the team: the chat itself, or a root's page. */
export function useChat(ports: ReviewPorts, panel = 'chat') {
  const { space, work, part, saver } = ports;
  const { client, standing, refresh, onSent } = useAi();
  const [conversations, setConversations] = useState<readonly Conversation[]>([]);
  const [current, setCurrent] = useState<Conversation | null>(null);
  const [trouble, setTrouble] = useState<string | null>(null);
  const [deciding, setDeciding] = useState<string | null>(null);
  /** The cards accepted here that the Mac can still take back. */
  const [undoable, setUndoable] = useState<ReadonlySet<string>>(new Set());
  /** The Mac did not answer the last time it was asked, so a run that is under way is not being followed. */
  const [lost, setLost] = useState(false);
  /** The place whose conversations the Mac was asked for, once it answered or could not: until then, there being none is not known. */
  const [known, setKnown] = useState<string | null>(null);
  const live = useRef(0);
  const currentId = useRef<string | null>(null);
  currentId.current = current?.id ?? null;
  const here = `${work}/${part}`;
  const still = useStill(here);

  const follow = useCallback(
    async (id: string) => {
      if (!client) return;
      const mine = ++live.current;
      let seen = 0;
      setLost(false);
      while (live.current === mine) {
        const answer = await client.ask(watchCall(work, id, seen), false);
        if (live.current !== mine) return;
        if (answer.kind === 'away') return setLost(true);
        const reply: AiReply = answer.reply;
        if (reply.type !== 'progress') return setTrouble(reply.type === 'refused' ? refusalText(reply.reason) : words.refusals.bad);
        seen = reply.version;
        setCurrent(reply.conversation);
        if (reply.done) return;
      }
    },
    [client, work],
  );

  const load = useCallback(async () => {
    if (!client) return setKnown(here);
    const answer = await client.ask(callText({ type: 'conversations', workId: work }), false);
    if (!still()) return;
    setKnown(here);
    if (answer.kind === 'away') return setLost(true);
    if (answer.reply.type !== 'conversations') return;
    const items = answer.reply.items;
    setConversations(items);
    if (currentId.current !== null) return;
    const mine = conversationRows(items).find((item) => item.turns[item.turns.length - 1]?.branch?.id === part);
    if (mine) {
      setCurrent(mine);
      if (isRunning(mine)) void follow(mine.id);
    }
  }, [client, work, part, here, still, follow]);

  useEffect(() => () => void ++live.current, []);
  useEffect(() => {
    live.current += 1;
    setDeciding(null);
    setLost(false);
    setCurrent(null);
    setConversations([]);
    setTrouble(null);
  }, [work, part]);

  // A request that waited was taken by the Mac: the conversation it started is followed.
  useEffect(
    () =>
      onSent((sent) => {
        if (sent.workId === work && isConversation(sent.conversationId)) void follow(sent.conversationId);
      }),
    [onSent, work, follow],
  );

  /** Answers once the question is kept, before the Mac has it; false while it is still hers to send. */
  const send = useCallback(
    async (text: string, quoted: Quoted | null): Promise<boolean> => {
      if (!client || !text.trim()) return false;
      const notSent = (why: string): false => {
        if (still()) setTrouble(why);
        return false;
      };
      setTrouble(null);
      // The one she wrote it in: she may open another while her text is saved.
      const conversationId = currentId.current;
      const revision = await settled(saver);
      // In another text those places are other words, and she asked about the ones she saw.
      if (quoted && quoted.revision !== revision) return notSent(words.refusals.stale);
      const selection = quoted && { revision: quoted.revision, ranges: quoted.ranges };
      const body = sendCall({ workId: work, branchId: part, text, conversationId, selection, panel });
      let going;
      try {
        going = client.submit(body, part);
      } catch {
        return notSent(es.chat.sendError);
      }
      // It is kept from this moment, so her words are on the screen while the Mac is reached.
      refresh();
      void going.then((sent) => {
        refresh();
        if (sent.kind === 'sent' && still()) void follow(sent.conversationId);
      });
      return true;
    },
    [client, saver, work, part, panel, still, refresh, follow],
  );

  /** Asks the Mac for a decision of hers; `changed` reads again what it wrote of the open part, given the conversation it answers. */
  const settle = useCallback(
    async (id: string, ask: (conversationId: string) => string, changed: (answered: Conversation) => void, stale?: string): Promise<Outcome> => {
      if (!client || !current) return undefined;
      setDeciding(id);
      setTrouble(null);
      // What she typed is in the file, and so on the Mac, before it writes.
      await saver.current?.flush();
      const answer = await client.ask(ask(current.id), true);
      const written = answer.kind === 'reply' && answer.reply.type === 'conversation';
      // The Mac wrote it; a read after a sync brings the change here, whatever part is on screen by now.
      const bring = () => client.ask(callText({ type: 'conversation', workId: work, conversationId: current.id }), true);
      if (!still()) return void (written && (await bring()));
      try {
        if (answer.kind === 'away') return { failed: words.decisionNeedsMac };
        if (answer.reply.type !== 'conversation') return notDone(answer.reply, stale);
        setCurrent(answer.reply.conversation);
        await bring();
        changed(answer.reply.conversation);
        return undefined;
      } finally {
        setDeciding(null);
      }
    },
    [client, current, work, still, saver],
  );

  /** She decided on a proposal: the Mac writes it, and the phone then syncs, so that the change reaches it. */
  const decide = useCallback(
    (view: ProposalView, choice: 'apply' | { readonly reject: string | null }) =>
      settle(view.id, (id) => decideCall(work, id, view, choice), () => {
        if (choice === 'apply' && view.proposal.target.endsWith(part)) ports.reread();
      }),
    [settle, work, part, ports],
  );

  const decideCard = useCallback(
    (card: ChangeCard, action: { readonly words: readonly (string | null)[] } | 'reject') =>
      settle(card.id, (id) => cardCall(work, id, card, action), (answered) => {
        const kept = cardOf(answered, card.id) ?? card;
        const taken = kept.items.filter((item) => item.status === 'accepted');
        if (taken.length && taken.every((item) => item.undoable)) setUndoable((ids) => new Set(ids).add(card.id));
        if (taken.some((item) => rereads(item.change).tree)) ports.reread();
      }),
    [settle, work, ports],
  );

  const undoCard = useCallback(
    (card: ChangeCard) =>
      settle(card.id, (id) => undoCall(work, id, card), () => {
        setUndoable((ids) => new Set([...ids].filter((one) => one !== card.id)));
        if (card.items.some((item) => rereads(item.change).tree)) ports.reread();
      }, es.chat.undoChanged),
    [settle, work, ports],
  );

  const cards: CardDoing = {
    busy: deciding !== null,
    undoable,
    apply: (card, hers) => decideCard(card, { words: hers }),
    reject: (card) => decideCard(card, 'reject'),
    undo: undoCard,
  };

  const stop = useCallback(async () => {
    if (client && current) await client.ask(callText({ type: 'stop', workId: work, conversationId: current.id }), false);
  }, [client, current, work]);

  const pick = useCallback(
    (item: Conversation | null) => {
      live.current += 1;
      setCurrent(item);
      setTrouble(null);
      if (item && isRunning(item)) void follow(item.id);
    },
    [follow],
  );

  /** Asks the Mac to rename, pin, delete or take back a conversation. Answers why it was not done, or nothing once it is. */
  const manage = useCallback(
    async (change: Managed): Promise<string | null> => {
      if (!client) return 'away';
      const answer = await client.ask(callText({ ...change, workId: work }), false);
      if (answer.kind === 'away') return 'away';
      const reply = answer.reply;
      if (reply.type !== 'conversations') return reply.type === 'refused' ? reply.reason : 'bad';
      if (!still()) return null;
      const items = reply.items;
      setConversations(items);
      setCurrent((was) => {
        if (change.type === 'deleteConversation' && was?.id === change.conversationId) return null;
        const found = items.find((one) => one.id === was?.id);
        // Only what she changed: a reply being written here is further on than what the Mac has saved of it.
        return was && found ? { ...was, title: found.title, pinned: found.pinned } : was;
      });
      return null;
    },
    [client, work, still],
  );

  /** Opens one of the work's conversations by its name in the engine, as a note kept from it asks: away from the Mac, as this device holds it. */
  const openById = useCallback(
    async (id: string) => {
      const answer = await client?.ask(callText({ type: 'conversations', workId: work }), false);
      if (!still()) return;
      if (answer?.kind !== 'reply') {
        const kept = space ? storedIn(space, work, id) : null;
        return void (kept && pick(kept));
      }
      if (answer.reply.type !== 'conversations') return;
      setConversations(answer.reply.items);
      const item = answer.reply.items.find((one) => one.id === id);
      if (item) pick(item);
    },
    [client, space, work, still, pick],
  );

  const queued = useQueued('chat', ports);

  return { cards, manage, openById, work, standing, conversations, current, queued, trouble, deciding, asking: known !== here, lost, load, send, decide, stop, pick, running: isRunning(current), conversationId: current?.id ?? null };
}
