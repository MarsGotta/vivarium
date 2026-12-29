// The two versions of a passage of the part on screen (P25, E124), with the Mac's rules: whether they are drawn in the text, what
// she answers, «Deshacer» and deciding later.
import type { CloudAnswer, CloudQuestion } from '@engine/bindings';
import { es } from '@ui/copy/es';
import { partName } from '@ui/rules/notebook-lines';
import { answeredOf, answeredWords, asksAgain, keepsBoth, versionPlaces } from '@ui/rules/two-versions';
import { useCallback, useEffect, useMemo, useState, type RefObject } from 'react';

import type { VersionChoice } from '../../editor-web/versions';
import type { Versions } from '../editor/EditorView';
import { useCloud } from '../lib/cloud-context';
import { useLaunchStep } from '../lib/launch-step';
import { onDevice } from '../model/cloud';
import type { Device } from '../model/copy';
import { useSpace } from '../lib/space-context';
import type { PartSaver } from '../model/saver';
import { takeWantedVersions } from '../model/versions-wanted';

const copy = es.cloud.question;
const ANSWERS = { first: 'mine', second: 'theirs', both: 'both' } as const;

interface Held {
  readonly work: string;
  readonly part: string;
  readonly saver: RefObject<PartSaver | null>;
  /** Saves what waits and reads the file again. */
  readonly reread: () => Promise<void> | void;
}

export function useTwoVersions({ work, part, saver, reread }: Held) {
  const { space, reading } = useSpace();
  const { status, now, name, refresh } = useCloud();
  const [opened, setOpened] = useState<string | null>(null);
  const [later, setLater] = useState<readonly string[]>([]);
  const [refused, setRefused] = useState<readonly string[]>([]);
  const [kept, setKept] = useState<(ReturnType<typeof answeredOf> & { words: string }) | null>(null);
  const [failed, setFailed] = useState(false);
  const found = status.questions.find((one) => one.kind !== 'deleted' && one.workId === work && one.branchId === part);
  const nodes = reading?.views[work]?.nodes;
  const node = nodes?.find(({ id }) => id === part);
  const question = useMemo(() => (found && node && nodes ? { ...found, title: partName(node, nodes) } : found), [found, node, nodes]);
  const placed = question !== undefined && question.places.length > 0 && !refused.includes(question.id);

  /** What she typed goes to the file first; false when it cannot, and nothing is done. */
  const settle = useCallback(async () => {
    await saver.current?.flush();
    return saver.current?.state !== 'unsaved' && !saver.current?.changedOutside;
  }, [saver]);

  const open = useCallback(async (id: string) => {
    if (!await settle()) return;
    await refresh();
    setLater((was) => was.filter((one) => one !== id));
    setOpened(id);
  }, [settle, refresh]);

  const putOff = useCallback((id: string) => {
    setLater((was) => [...was, id]);
    setOpened(null);
  }, []);

  const answer = useCallback(async (asked: CloudQuestion, choice: CloudAnswer) => {
    if (!space || !await settle()) return;
    const said = answeredWords(asked, choice);
    const answered = answeredOf(asked, status.questions);
    setFailed(false);
    setOpened(null);
    try {
      await space.answerCloudQuestion(asked.id, JSON.stringify(choice));
      setKept(said === null ? null : { ...answered, words: onDevice(said, name as Device) });
    } catch {
      setFailed(true);
    }
    await refresh();
    await reread();
  }, [space, settle, refresh, reread, name, status.questions]);

  // Asked again about that file: the notice of her first answer must not act on the new question.
  useEffect(() => {
    if (kept && asksAgain(kept, status.questions)) setKept(null);
  }, [kept, status.questions]);

  const undo = useCallback(async () => {
    if (!space || !kept || !await settle()) return;
    setKept(null);
    try {
      await space.undoCloudAnswer(kept.id);
      await refresh();
      await reread();
      setOpened(kept.id);
    } catch {
      // It stays on offer: «Deshacer» is how she tries again.
      setKept({ ...kept, words: copy.failed });
    }
  }, [space, kept, settle, refresh, reread]);

  useEffect(() => {
    if (found && takeWantedVersions(found.id)) void open(found.id);
  }, [found, open]);
  useLaunchStep('differences', () => found && void open(found.id));

  const shown = placed && opened === question.id;
  const versions = useMemo<Versions | null>(() => (shown && question ? { places: versionPlaces(question, name, now), words: { pick: copy.pick, both: keepsBoth(question) ? copy.keepBothInText : null, later: copy.later } } : null), [shown, question, name, now]);

  const choose = useCallback((choice: VersionChoice | 'refused') => {
    if (!question) return;
    if (choice === 'later') putOff(question.id);
    else if (choice === 'refused') setRefused((was) => [...was, question.id]);
    else void answer(question, ANSWERS[choice]);
  }, [question, putOff, answer]);

  return { question, placed, versions, later: question !== undefined && later.includes(question.id), kept, failed, open, putOff, answer, choose, undo, dismiss: useCallback(() => setKept(null), []) };
}

export type VersionsControl = ReturnType<typeof useTwoVersions>;
