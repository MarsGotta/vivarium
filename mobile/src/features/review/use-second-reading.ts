// «Aprobar» on the phone (E83, E84): the Mac has the other model read the part first, and the sheet says how that goes. It never
// stops her: without the Mac or without AI she approves at once, she can go on writing while it reads, and she can approve without
// waiting. Approving is the engine's own change of deliveries, with «Deshacer»; that there was no reading is kept for the Mac.
import { useCallback, useEffect, useEffectEvent, useMemo, useRef, useState } from 'react';
import { agree, es, fill } from '@ui/copy/es';
import type { Model, OutsidePassage, SecondReadingAsk, SecondReadingRun, SecondReadingSkip, SecondReadingTrigger, TypeInfo, Undoable } from '@engine/bindings';

import { wantsReading, type NamedPart, type Refused } from '@ui/rules/review/second-reading';
import { useAi } from '../team/ai-context';
import { useHub } from '../phone/hub-context';
import { outcomeOfCall } from '../../space/reviewed';
import { useStill } from '../../platform/use-still';
import { callText, type AiCall, type AiReply } from '../team/ai';
import { review as words } from '../../copy/copy';
import { sheetCard } from './second-reading-model';
import { useNotice } from '../../ui/board';
import { newId } from './use-review';
import { settled, type ReviewPorts } from '../../editor/part-ports';
import { READING_POLL_MS } from './use-reading';
import type { CardAct } from '@ui/rules/review/second-reading';

const copy = es.secondReading;

/** The parts whose reading this phone asked for, so that coming back to one looks at it again. */
const asked = new Set<string>();

/** For tests: forgets what was asked. */
export const forgetReadings = (): void => asked.clear();

type Told = Extract<AiReply, { type: 'secondReading' }>;
type Answer = { readonly told: Told } | { readonly busy: boolean } | null;

export interface SecondReadingPart {
  /** What the desktop's card needs of the part: its name, and its kit's noun and gender. */
  readonly named: { readonly label: string; readonly level: Pick<TypeInfo, 'noun' | 'gender'> };
  readonly draft: boolean;
  readonly reopened: boolean;
}

/** For Entregas: whether approving this part waits for another model to read it, which is then done where the part is written.
 * Without the Mac or without AI the answer is at once, so that approving is too. */
export function useReadsFirst(work: string): (part: string) => false | Promise<boolean> {
  const { client, standing } = useAi();
  const { facts } = useHub();
  return useCallback(
    (part) => {
      if (asked.has(`${work}/${part}`)) return Promise.resolve(true);
      if (standing !== 'ready' || !client) return false;
      const call: AiCall = { type: 'secondReading', id: newId(), workId: work, claude: facts?.claude === true, codex: facts?.codex === true, ask: { kind: 'read', branchId: part } };
      return client.ask(callText(call), true).then((sent) => sent.kind === 'reply' && sent.reply.type === 'secondReading' && wantsReading(sent.reply.offer));
    },
    [client, standing, facts?.claude, facts?.codex, work],
  );
}

export interface SecondReadingSetting {
  /** Null until the Mac says. */
  readonly on: boolean | null;
  readonly saving: boolean;
  readonly failed: boolean;
  readonly toggle: () => void;
}

/** «Segunda lectura antes de aprobar», which the Mac keeps: read when the page opens, and asked of it when she changes it. */
export function useSecondReadingSetting(connectedToMac: boolean): SecondReadingSetting {
  const { client } = useAi();
  const { facts } = useHub();
  const [on, setOn] = useState<boolean | null>(null);
  const [saving, setSaving] = useState(false);
  const [failed, setFailed] = useState(false);
  const tell = useCallback(
    async (enabled: boolean | null): Promise<boolean | null> => {
      if (!client) return null;
      const call: AiCall = { type: 'secondReading', id: newId(), workId: '', claude: facts?.claude === true, codex: facts?.codex === true, ask: { kind: 'setting', enabled } };
      const sent = await client.ask(callText(call), false);
      return sent.kind === 'reply' && sent.reply.type === 'secondReading' ? sent.reply.enabled : null;
    },
    [client, facts?.claude, facts?.codex],
  );
  useEffect(() => {
    if (connectedToMac) void tell(null).then((kept) => (kept === null ? undefined : setOn(kept)));
  }, [connectedToMac, tell]);
  const toggle = useCallback(() => {
    if (on === null || saving) return;
    setSaving(true);
    setFailed(false);
    void tell(!on).then((kept) => {
      setSaving(false);
      if (kept === null) setFailed(true);
      else setOn(kept);
    });
  }, [on, saving, tell]);
  return { on, saving, failed, toggle };
}

export type SecondReadingController = ReturnType<typeof useSecondReading>;

export function useSecondReading(ports: ReviewPorts, part: SecondReadingPart | null, comments: () => Promise<void>, approved?: () => void) {
  const { space, work, part: partId, saver, reread, readings = [] } = ports;
  const { client, standing } = useAi();
  const { facts } = useHub();
  const { notice, say, hush } = useNotice();
  const [asking, setAsking] = useState(false);
  const [run, setRun] = useState<SecondReadingRun | null>(null);
  const [refused, setRefused] = useState<Refused | null>(null);
  const [open, setOpen] = useState(false);
  const [changes, setChanges] = useState<readonly OutsidePassage[] | 'none' | null>(null);
  const here = `${work}/${partId}`;
  const still = useStill(here);
  /** Each «Aprobar» and each part is a new turn: what an earlier one was told is dropped. */
  const turn = useRef(0);
  const claude = facts?.claude === true;
  const codex = facts?.codex === true;
  const connected = useMemo<Model[]>(() => [...(claude ? (['claude'] as const) : []), ...(codex ? (['codex'] as const) : [])], [claude, codex]);

  useEffect(() => {
    turn.current += 1;
    setAsking(false);
    setRun(null);
    setRefused(null);
    setOpen(false);
    setChanges(null);
    hush();
  }, [here, hush]);

  const ask = useCallback(
    async (what: SecondReadingAsk, bring: boolean): Promise<Answer> => {
      if (!client) return null;
      const call: AiCall = { type: 'secondReading', id: newId(), workId: work, claude: facts?.claude === true, codex: facts?.codex === true, ask: what };
      const sent = await client.ask(callText(call), bring);
      if (sent.kind === 'away') return null;
      if (sent.reply.type === 'secondReading') return { told: sent.reply };
      return { busy: sent.reply.type === 'refused' && sent.reply.reason === 'busy' };
    },
    [client, work, facts?.claude, facts?.codex],
  );

  /** Approves the part as it is: with `skipped`, the Mac's history says why nobody read it. */
  const give = useCallback(
    async (skipped: SecondReadingSkip | null, done: string = copy.approved[part?.named.level.gender ?? 'feminine']) => {
      if (!space || !part) return;
      turn.current += 1;
      setAsking(false);
      setRun(null);
      setRefused(null);
      setOpen(false);
      asked.delete(here);
      if ((await settled(saver)) === null) return say({ text: words.troubles.stale });
      if (skipped) space.phoneUnread(work, partId, JSON.stringify(skipped), JSON.stringify('approve'));
      const out = outcomeOfCall<Undoable>(() => space.changeDeliveries(work, JSON.stringify([{ branchId: partId, change: { kind: 'approve' } }])));
      if (out.kind !== 'done') return say({ text: es.control.failed });
      const token = out.value.undo;
      void reread();
      const undo = () => {
        if (outcomeOfCall(() => space.takeBack(work, token ?? '')).kind !== 'done') say({ text: es.calendar.changedSince });
        void reread();
      };
      const text = fill(done, { label: part.named.label });
      say(token ? { text, action: copy.undo, act: undo } : { text });
      if (still()) approved?.();
    },
    [space, part, saver, work, partId, here, still, reread, say, approved],
  );

  const start = useCallback(
    async (trigger: SecondReadingTrigger, reader: Model, model: Model | null, bring: boolean) => {
      const mine = turn.current;
      setRefused(null);
      setRun(null);
      setAsking(true);
      const answer = await ask({ kind: 'start', branchId: partId, request: { trigger, model } }, bring);
      if (turn.current !== mine) return;
      setAsking(false);
      if (!answer || !('told' in answer)) return setRefused({ trigger, reader, busy: answer?.busy ?? false });
      if (!answer.told.run) {
        if (trigger === 'approve') await give('noModel');
        return;
      }
      asked.add(here);
      setRun(answer.told.run);
    },
    [ask, partId, here, give],
  );

  /** «Aprobar»: asks for the reading first when another model is there to make it. */
  const approve = useCallback(async () => {
    if (!part?.draft) return;
    // Asked again while it is on its way or reading, or once it has been read: she approves.
    if (asking) return give('declined');
    if (run?.trigger === 'approve' && (run.ended === null || run.ended === 'done')) return give(run.ended === null ? 'declined' : null);
    // Its reading is on its way to this screen: the card comes to the front.
    if (!run && asked.has(here)) return setOpen(true);
    const revision = await settled(saver);
    if (!still()) return;
    if (revision === null) return say({ text: words.troubles.stale });
    if (standing !== 'ready' || !client) return give('noModel');
    const mine = turn.current;
    setRefused(null);
    setRun(null);
    setAsking(true);
    setOpen(true);
    const answer = await ask({ kind: 'read', branchId: partId }, true);
    if (turn.current !== mine) return;
    if (!answer) return give('noModel');
    if (!('told' in answer)) {
      if (!answer.busy) return give('noModel');
      setAsking(false);
      return setRefused({ trigger: 'approve', reader: connected[0] ?? 'claude', busy: true });
    }
    const { offer } = answer.told;
    if (!offer?.enabled) return give('off');
    if (!offer.reader) return give('noModel');
    if (offer.record?.outcome === 'ran' && offer.record.trigger === 'approve') return give(null);
    await start('approve', offer.reader, null, false);
  }, [part?.draft, asking, run, saver, standing, client, ask, partId, here, still, connected, give, start, say]);

  /** After she accepts a draft an AI wrote: the other model reads it, when the setting asks. Its comments go to the panel. */
  const afterDraft = useCallback(async () => {
    if (standing !== 'ready') return;
    const answer = await ask({ kind: 'read', branchId: partId }, true);
    if (!answer || !('told' in answer)) return;
    const { offer } = answer.told;
    if (offer?.enabled && offer.reader && still()) await start('draftAccepted', offer.reader, null, false);
  }, [standing, ask, partId, still, start]);

  /** The reading ended: what it left is brought over, and a clean one before approving approves by itself. */
  const finish = useCallback(async () => {
    const mine = turn.current;
    const answer = await ask({ kind: 'read', branchId: partId }, true);
    await reread();
    await comments();
    if (turn.current !== mine || !answer || !('told' in answer)) return;
    const ended = answer.told.run;
    asked.delete(here);
    if (!ended) return setRun(null);
    if (ended.ended === 'cancelled') {
      setRun(null);
      return say({ text: copy.stopped, action: copy.goOn, act: () => void start(ended.trigger, ended.reader, ended.reader, true) });
    }
    if (ended.ended === 'done' && ended.trigger === 'approve' && ended.comments === 0 && ended.changed === 0 && part?.draft) {
      return give(null, copy.approvedClean[part.named.level.gender]);
    }
    setRun(ended);
  }, [ask, partId, reread, comments, here, say, start, give, part]);

  const running = run !== null && run.ended === null;
  const finishing = useRef(finish);
  finishing.current = finish;
  useEffect(() => {
    if (!running) return undefined;
    let busy = false;
    const timer = setInterval(() => {
      if (busy) return;
      busy = true;
      void ask({ kind: 'read', branchId: partId }, false)
        .then(async (answer) => {
          if (!answer || !('told' in answer) || !still()) return;
          const told = answer.told.run;
          if (told && told.ended === null) setRun(told);
          else await finishing.current();
        })
        .finally(() => {
          busy = false;
        });
    }, READING_POLL_MS);
    return () => clearInterval(timer);
  }, [running, ask, partId, still]);

  // She left while it read and came back.
  const known = part !== null;
  const comeBack = useEffectEvent(() => {
    if (standing === 'ready' && known && asked.has(here)) void finishing.current();
  });
  useEffect(() => comeBack(), [here, standing, known]);

  const stop = useCallback(async () => {
    await ask({ kind: 'stop', branchId: partId }, false);
    await finishing.current();
  }, [ask, partId]);

  const showChanges = useCallback(() => {
    if (changes !== null) return setChanges(null);
    const out = space ? outcomeOfCall<OutsidePassage[] | null>(() => space.approvedChanges(work, partId)) : null;
    setChanges(out?.kind === 'done' ? out.value ?? 'none' : 'none');
  }, [changes, space, work, partId]);

  const putAway = useCallback(() => {
    turn.current += 1;
    setAsking(false);
    setRun(null);
    setRefused(null);
    setOpen(false);
    asked.delete(here);
  }, [here]);

  /** «Seguir en borrador»: the card goes, and a part she changed after approving stays a draft. */
  const keepDraft = useCallback(async () => {
    putAway();
    if (!part?.reopened || !space) return;
    const revision = await settled(saver);
    if (revision === null) return say({ text: words.troubles.stale });
    const out = outcomeOfCall(() => space.keepDraft(work, partId, revision));
    if (out.kind !== 'done') return say({ text: es.control.failed });
    await reread();
  }, [putAway, part?.reopened, space, saver, work, partId, reread, say]);

  const act = useCallback(
    async (what: CardAct | 'goOnWriting') => {
      const reader = run?.reader ?? refused?.reader ?? connected[0] ?? 'claude';
      const trigger = run?.trigger ?? refused?.trigger ?? 'approve';
      switch (what) {
        case 'goOnWriting':
          return setOpen(false);
        case 'stop':
          return stop();
        case 'approve': {
          if (running) void ask({ kind: 'stop', branchId: partId }, false);
          // Read and listed, the Mac's history already has it; dropped, stopped or unable to, it says she went on without.
          return give(run?.ended === 'done' ? null : run?.ended || refused ? 'failed' : running || asking ? 'declined' : null);
        }
        case 'draft':
          return keepDraft();
        case 'again':
          return start(trigger, reader, reader, true);
        case 'other': {
          const other = connected.find((model) => model !== reader) ?? reader;
          return start(trigger, other, other, true);
        }
        case 'changes':
          return showChanges();
      }
    },
    [run, refused, connected, running, asking, ask, partId, give, keepDraft, start, showChanges, stop],
  );

  const card = part && !asking
    ? sheetCard({ run, refused, reopened: part.reopened, changesShown: changes !== null }, { part: part.named as NamedPart, readings, connected, now: Math.floor(Date.now() / 1000) })
    : null;
  /** The line under the part's name while the sheet is closed, or that opens it. */
  const line = card && !open ? card.title : null;
  const approveLabel = card?.kind === 'reopened' ? agree(copy.keep, part?.named.level.gender ?? 'feminine') : copy.approve;

  return {
    asking,
    run,
    card,
    line,
    open: open && (asking || card !== null),
    changes,
    notice,
    hush,
    approveLabel,
    approve,
    afterDraft,
    act,
    show: () => setOpen(true),
    close: () => setOpen(false),
  };
}
