// The chat of the part, run by the Mac: what she writes goes to the Mac's team (through the queue when the Mac is away), the run's
// progress comes back as it is written, and each proposal waits for her decision, which the Mac's engine carries out. Nothing here
// applies model text: a decision is a request, and its result reaches this phone by a sync.
import { useCallback, useEffect, useRef, useState } from 'react';
import type { Conversation } from '@engine/bindings';

import { useAi } from '../lib/ai-context';
import { storedIn, type Stored } from '../lib/stored-talk';
import { useSpace } from '../lib/space-context';
import { conversationRows, decideCall, isRunning, refusalText, sendCall, watchCall, type AiReply, type ProposalView } from '../model/ai';
import { ai as words } from '../model/copy';
import { isConversation } from '../model/entries';
import type { Outcome } from '../model/waits';
import type { ReviewPorts } from './use-review';

/** What she selected, to ask about it: the words and where they are. */
export interface Quoted {
  readonly quote: string;
  readonly ranges: readonly unknown[];
}

export type ChatController = ReturnType<typeof useChat>;

const call = (callJson: Record<string, unknown>): string => JSON.stringify(callJson);

/** `panel` is the app's word for where she is, which the desktop's chat tells the team: the chat itself, or a root's page. */
export function useChat(ports: ReviewPorts, panel = 'chat') {
  const { space, work, part, saver } = ports;
  const { client, standing, refresh, onSent } = useAi();
  const { reload } = useSpace();
  const [conversations, setConversations] = useState<readonly Conversation[]>([]);
  const [current, setCurrent] = useState<Conversation | null>(null);
  const [trouble, setTrouble] = useState<string | null>(null);
  const [deciding, setDeciding] = useState<string | null>(null);
  /** The Mac did not answer the last time it was asked, so a run that is under way is not being followed. */
  const [lost, setLost] = useState(false);
  /** The place whose conversations the Mac was asked for, once it answered or could not: until then, there being none is not known. */
  const [known, setKnown] = useState<string | null>(null);
  const live = useRef(0);
  const currentId = useRef<string | null>(null);
  currentId.current = current?.id ?? null;
  /** Where the screen is now: an answer about the place it left changes nothing of what it shows. */
  const here = useRef('');
  here.current = `${work}/${part}`;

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
    const asked = `${work}/${part}`;
    if (!client) return setKnown(asked);
    const answer = await client.ask(call({ type: 'conversations', workId: work }), false);
    if (here.current !== asked) return;
    setKnown(asked);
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
  }, [client, work, part, follow]);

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

  const send = useCallback(
    async (text: string, quoted?: Quoted | null) => {
      if (!client || !text.trim()) return false;
      setTrouble(null);
      await saver.current?.flush();
      const revision = saver.current?.revision ?? '';
      const selection = quoted ? { revision, ranges: quoted.ranges } : null;
      const body = sendCall({ workId: work, branchId: part, text, conversationId: currentId.current, selection, panel });
      const going = client.submit(body, part);
      // It is kept from this moment, so her words are on the screen while the Mac is reached.
      refresh();
      const sent = await going;
      refresh();
      if (sent.kind === 'sent' && here.current === `${work}/${part}`) await follow(sent.conversationId);
      return true;
    },
    [client, saver, work, part, panel, refresh, follow],
  );

  /** She decided on a proposal: the Mac writes it, and the phone then syncs, so that the change reaches it. */
  const decide = useCallback(
    async (view: ProposalView, choice: 'apply' | { readonly reject: string | null }): Promise<Outcome> => {
      if (!client || !current) return undefined;
      setDeciding(view.id);
      setTrouble(null);
      // What she typed is in the file, and so on the Mac, before it writes.
      await saver.current?.flush();
      const answer = await client.ask(decideCall(work, current.id, view, choice), true);
      const written = answer.kind === 'reply' && answer.reply.type === 'conversation';
      // The Mac wrote it; a read after a sync brings the change here, whatever part is on screen by now.
      const bring = () => client.ask(call({ type: 'conversation', workId: work, conversationId: current.id }), true);
      if (here.current !== `${work}/${part}`) return void (written && (await bring()));
      try {
        if (answer.kind === 'away') return { failed: words.decisionNeedsMac };
        if (answer.reply.type !== 'conversation') return { failed: answer.reply.type === 'refused' ? refusalText(answer.reply.reason) : words.decisionFailed };
        setCurrent(answer.reply.conversation);
        await bring();
        reload();
        if (choice === 'apply' && view.proposal.target.endsWith(part)) ports.reread();
        return undefined;
      } finally {
        setDeciding(null);
      }
    },
    [client, current, work, part, saver, reload, ports],
  );

  const stop = useCallback(async () => {
    if (client && current) await client.ask(call({ type: 'stop', workId: work, conversationId: current.id }), false);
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
    async (change: { readonly type: string; readonly conversationId: string; readonly [key: string]: unknown }): Promise<string | null> => {
      if (!client) return 'away';
      const asked = `${work}/${part}`;
      const answer = await client.ask(call({ ...change, workId: work }), false);
      if (answer.kind === 'away') return 'away';
      const reply = answer.reply;
      if (reply.type !== 'conversations') return reply.type === 'refused' ? reply.reason : 'bad';
      if (here.current !== asked) return null;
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
    [client, work, part],
  );

  /** Opens one of the work's conversations by its name in the engine, as a note kept from it asks: away from the Mac, as this device holds it. */
  const openById = useCallback(
    async (id: string) => {
      const answer = await client?.ask(call({ type: 'conversations', workId: work }), false);
      if (answer?.kind !== 'reply') {
        const kept = space ? storedIn(space as unknown as Stored, work, id) : null;
        return void (kept && pick(kept));
      }
      if (answer.reply.type !== 'conversations') return;
      setConversations(answer.reply.items);
      const item = answer.reply.items.find((one) => one.id === id);
      if (item) pick(item);
    },
    [client, space, work, pick],
  );

  return { manage, openById, work, standing, conversations, current, trouble, deciding, asking: known !== here.current, lost, load, send, decide, stop, pick, running: isRunning(current), conversationId: current?.id ?? null };
}
