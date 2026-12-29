// The only thing the copy asks: two versions of one passage, or deleted on one device and changed on another. Both stay saved. The
// same card stands on the page of the copy and rises over the text it is about.
import type { CloudAnswer, CloudQuestion } from '@engine/bindings';
import { es } from '@ui/copy/es';
import { type QuestionWords, questionWords } from '@ui/rules/cloud';
import { answeredOf, answeredWords, asksAgain, keepsBoth } from '@ui/rules/two-versions';
import { router } from 'expo-router';
import { useEffect, useState, useSyncExternalStore } from 'react';
import { Text, View } from 'react-native';

import { useCloud } from '../lib/cloud-context';
import { useSpace } from '../lib/space-context';
import { onDevice } from '../model/cloud';
import type { Device } from '../model/copy';
import { wantVersions } from '../model/versions-wanted';
import { UndoToast } from '../ui/undo-toast';
import { usePalette } from '../theme/palette';
import { Btn, Card, prose } from '../ui/kit';

const copy = es.cloud.question;

function Differences({ question, said }: { question: CloudQuestion; said: QuestionWords }) {
  const p = usePalette();
  const { name } = useCloud();
  const version = (where: string, text: string) => (
    <View style={{ padding: 12, borderRadius: 12, borderWidth: 1, borderColor: p.line2 }}>
      <Text style={{ fontSize: 13, fontWeight: '600', color: p.ink2 }}>{where}</Text>
      <Text style={[prose(false), { marginTop: 4, fontSize: 17, lineHeight: 25, color: p.ink }]}>{text}</Text>
    </View>
  );
  return question.passages.map((passage, at) => (
    <View key={at} style={{ marginTop: 10, gap: 8 }}>
      {version(onDevice(said.here, name as Device), passage.here)}
      {version(said.there, passage.there)}
    </View>
  ));
}

interface Asked {
  readonly question: CloudQuestion;
  readonly onAnswer: (answer: CloudAnswer) => void;
  /** «Ver diferencias» when the two can be drawn in the text; without it they open here, in the card. */
  readonly onDifferences?: (() => void) | undefined;
  readonly onLater?: (() => void) | undefined;
  readonly failed?: boolean;
  /** The answers side by side, as the iPad's card at the foot has them. */
  readonly row?: boolean;
}

/** What a question says and what can be answered to it. */
export function QuestionBody({ question, onAnswer, onDifferences, onLater, failed, row }: Asked) {
  const p = usePalette();
  const { now, name } = useCloud();
  const [open, setOpen] = useState(false);
  const said = questionWords(question, now);
  const deleted = question.kind === 'deleted';
  const here = (text: string) => onDevice(text, name as Device);
  const passages = !deleted && question.passages.length > 0;
  return (
    <>
      <Text accessibilityRole="header" style={{ fontSize: 17, lineHeight: 22, fontWeight: '600', color: p.ink }}>{said.title}</Text>
      <Text style={{ marginTop: 4, fontSize: 14, lineHeight: 20, color: p.ink2 }}>{here(said.why)}</Text>
      <View style={{ marginTop: 10, gap: 8, ...(row ? { flexDirection: 'row', flexWrap: 'wrap' } : {}) }}>
        {deleted ? (
          <>
            <Btn wide={!row} small={row} variant="secondary" label={copy.keep} onPress={() => onAnswer('keep')} testID="answer-keep" />
            <Btn wide={!row} small={row} variant="quiet" label={copy.remove} onPress={() => onAnswer('remove')} testID="answer-remove" />
          </>
        ) : (
          <>
            <Btn wide={!row} small={row} variant="secondary" label={said.theirs} onPress={() => onAnswer('theirs')} testID="answer-theirs" />
            <Btn wide={!row} small={row} variant="secondary" label={here(said.mine)} onPress={() => onAnswer('mine')} testID="answer-mine" />
          </>
        )}
        {onDifferences ? <Btn wide={!row} small={row} variant="quiet" label={copy.differences} onPress={onDifferences} testID="answer-differences" /> : null}
        {!onDifferences && passages ? (
          <>
            {keepsBoth(question) ? <Btn wide={!row} small={row} variant="secondary" label={copy.keepBoth} onPress={() => onAnswer('both')} testID="answer-both" /> : null}
            <Btn wide={!row} small={row} variant="quiet" label={open ? copy.hide : copy.differences} onPress={() => setOpen((was) => !was)} testID="answer-differences" />
          </>
        ) : null}
        {onLater ? <Btn wide={!row} small={row} variant="quiet" label={copy.later} onPress={onLater} testID="answer-later" /> : null}
      </View>
      {open ? <Differences question={question} said={said} /> : null}
      {failed ? <Text accessibilityRole="alert" style={{ marginTop: 8, fontSize: 13, color: p.ink2 }}>{copy.failed}</Text> : null}
    </>
  );
}

/** To the part, where the two versions are drawn in the text. */
function seeInText({ id, workId, branchId, title }: CloudQuestion): void {
  if (workId === null || branchId === null) return;
  wantVersions(id);
  router.push({ pathname: '/escribir', params: { work: workId, part: branchId, title: title ?? '' } });
}

// The notice of what she eliminated outlives the card, which goes with its question.
let removed: (ReturnType<typeof answeredOf> & { readonly words: string }) | null = null;
const listeners = new Set<() => void>();
const listen = (listener: () => void) => {
  listeners.add(listener);
  return () => void listeners.delete(listener);
};
function tell(next: typeof removed): void {
  removed = next;
  listeners.forEach((listener) => listener());
}

/** Over the page of the copy: what she eliminated, with «Deshacer». */
export function RemovedNotice() {
  const { space, reload } = useSpace();
  const { status, refresh } = useCloud();
  const notice = useSyncExternalStore(listen, () => removed);
  useEffect(() => {
    if (notice && asksAgain(notice, status.questions)) tell(null);
  }, [notice, status.questions]);
  if (!notice) return null;
  const undo = () => {
    tell(null);
    // It stays on offer: «Deshacer» is how she tries again.
    void space?.undoCloudAnswer(notice.id).catch(() => tell({ ...notice, words: copy.failed })).then(refresh).then(reload);
  };
  return <UndoToast text={notice.words} undo={undo} dismiss={() => tell(null)} />;
}

/** The card on the page of the copy. */
export function CloudQuestionCard({ question }: { question: CloudQuestion }) {
  const { space, reading, reload } = useSpace();
  const { status, refresh } = useCloud();
  const [failed, setFailed] = useState(false);
  const answer = (choice: CloudAnswer) => {
    setFailed(false);
    // Read before answering: a part she eliminates is in no tree afterwards.
    const part = reading?.views[question.workId ?? '']?.nodes.find((node) => node.id === question.branchId);
    const words = choice === 'remove' ? answeredWords(question, choice, part) : null;
    const answered = answeredOf(question, status.questions);
    void space
      ?.answerCloudQuestion(question.id, JSON.stringify(choice))
      .then(
        () => (words === null ? undefined : tell({ ...answered, words })),
        () => setFailed(true),
      )
      .then(refresh)
      // A part that went, or came in place of another, is read into the tree again.
      .then(reload);
  };
  return (
    <Card ring testID={`question-${question.id}`} style={{ marginTop: 12 }}>
      <QuestionBody question={question} onAnswer={answer} failed={failed} onDifferences={question.places.length > 0 ? () => seeInText(question) : undefined} />
    </Card>
  );
}
