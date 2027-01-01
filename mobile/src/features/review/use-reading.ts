// «Que la lea la IA» on the phone: the readings the work's kit offers, the ones she marked last and the ones under way. The Mac
// makes them over its copy of the part, after the sync that brings it up to date, and what they find comes back as comments.
import { useCallback, useEffect, useState } from 'react';
import type { LastReading, Model, ReadingRequest, ReviewReading } from '@engine/bindings';

import { useAi } from '../team/ai-context';
import { useHub } from '../phone/hub-context';
import { outcomeOfCall } from '../../space/reviewed';
import { useStill } from '../../platform/use-still';
import { callText, refusalText, standingLine, type AiReply } from '../team/ai';
import type { ReadingNews } from '../team/ai';
import { review as words } from '../../copy/copy';
import type { Outcome } from '../../platform/waits';
import { newId } from './use-review';
import { settled, type ReviewPorts } from '../../editor/part-ports';

/** How often the Mac is asked how the readings go. */
export const READING_POLL_MS = 3_000;

export type ReadingController = ReturnType<typeof useReading>;

const newsOf = (reply: AiReply): ReadingNews | null => (reply.type === 'reading' ? reply : null);

export function useReading(ports: ReviewPorts, watching: boolean, comments: () => Promise<void>) {
  const { space, work, part, editor, saver, readings = [] } = ports;
  const { client, standing } = useAi();
  const { facts } = useHub();
  const [marked, setMarked] = useState<readonly string[] | null>(null);
  const [news, setNews] = useState<ReadingNews | null>(null);
  const [stopped, setStopped] = useState(false);
  /** She asked to read it again though nothing changed. */
  const [again, setAgain] = useState(false);
  const running = news?.running ?? false;
  const still = useStill(`${work}/${part}`);

  const chosen = readings.filter((reading) => (marked ? marked.includes(reading.id) : reading.chosen)).map((reading) => reading.id);

  useEffect(() => {
    setNews(null);
    setStopped(false);
    setAgain(false);
    const out = space ? outcomeOfCall<string[] | null>(() => space.readingChoice(undefined)) : null;
    setMarked(out?.kind === 'done' ? out.value : null);
  }, [space, work, part]);

  /** Asks the Mac how the part's readings stand; `bring` syncs first, so what they found is on the phone. */
  const look = useCallback(
    async (bring: boolean): Promise<ReadingNews | null> => {
      if (!client) return null;
      const asked = await client.ask(callText({ type: 'reading', workId: work, branchId: part }), bring);
      const told = asked.kind === 'reply' ? newsOf(asked.reply) : null;
      if (told && still()) setNews(told);
      return told;
    },
    [client, work, part, still],
  );

  /** What a run left is brought over and drawn. */
  const bringIn = useCallback(async () => {
    await look(true);
    await comments();
  }, [look, comments]);

  useEffect(() => {
    if (watching && standing === 'ready') void look(false);
  }, [watching, standing, look]);

  useEffect(() => {
    if (!running) return undefined;
    let busy = false;
    const timer = setInterval(() => {
      if (busy) return;
      busy = true;
      void look(false)
        .then((told) => (told && !told.running ? bringIn() : undefined))
        .finally(() => {
          busy = false;
        });
    }, READING_POLL_MS);
    return () => clearInterval(timer);
  }, [running, look, bringIn]);

  const toggle = useCallback(
    (id: string) => {
      const next = readings.map((reading) => reading.id).filter((other) => (other === id ? !chosen.includes(id) : chosen.includes(other)));
      setMarked(next);
      if (space) outcomeOfCall<string[] | null>(() => space.readingChoice(JSON.stringify(next)));
    },
    [readings, chosen, space],
  );

  const ask = useCallback(
    async (asked: readonly string[], model: Model | null): Promise<Outcome> => {
      if (!client || asked.length === 0) return undefined;
      const revision = await settled(saver);
      if (revision === null) return { failed: words.troubles.stale };
      const ranges = (await editor.current?.ask({ kind: 'passage' }))?.ranges ?? null;
      if (!still()) return undefined;
      const request: ReadingRequest = { readings: [...asked], revision, selection: ranges && { ranges, revision }, model };
      const sent = await client.ask(callText({ type: 'read', id: newId(), workId: work, branchId: part, request }), true);
      if (!still()) return undefined;
      if (sent.kind === 'away') return { failed: standingLine('away') ?? words.troubles.failed };
      if (sent.reply.type === 'refused') return { failed: refusalText(sent.reply.reason) };
      setStopped(false);
      setAgain(false);
      // Drawn at once, before the Mac is asked how it goes.
      setNews({ running: true, asked: [...asked], progress: [], last: news?.last ?? null, writers: news?.writers ?? [] });
      return undefined;
    },
    [client, saver, editor, work, part, still, news],
  );

  const start = useCallback(() => ask(readings.map((reading) => reading.id).filter((id) => chosen.includes(id)), null), [ask, readings, chosen]);

  /** Goes on from the reading it stopped in: with Codex when Claude's limit stopped it, or with whoever it was. */
  const goOn = useCallback((from: number, model: Model | null) => ask((news?.asked ?? []).slice(from), model), [ask, news]);

  const stop = useCallback(async (): Promise<Outcome> => {
    const sent = await client?.ask(callText({ type: 'stopReading', workId: work, branchId: part }), false);
    if (!sent || sent.kind === 'away') return { failed: standingLine('away') ?? words.troubles.failed };
    if (still()) setStopped(true);
    await bringIn();
    return undefined;
  }, [client, work, part, still, bringIn]);

  const last: LastReading | null = news?.last ?? null;
  return { offered: readings as readonly ReviewReading[], chosen, news: stopped ? null : news, last, running, again, standing, codex: facts?.codex === true, toggle, start, goOn, stop, readAgain: () => setAgain(true), dismiss: () => setStopped(true) };
}
