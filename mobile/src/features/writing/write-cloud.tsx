// What the copy says over the part she has open: the two versions of one of its passages, and for a moment that another device
// changed it. Neither moves the text nor the caret.
import { agree, es, fill } from '@ui/copy/es';
import { useEffect, useState } from 'react';
import { Pressable, Text, View } from 'react-native';

import { useCloud } from '../cloud/cloud-context';
import type { Part } from '../../space/part';
import { usePalette, withAlpha } from '../../theme/palette';
import { Icon } from '../../ui/Icon';
import { IconButton } from '../../ui/kit';
import { Sheet } from '../../ui/sheet';
import { UndoToast } from '../../ui/undo-toast';
import { QuestionBody } from '../cloud/cloud-questions';
import type { VersionsControl } from './use-two-versions';
import { useKeyboard } from '../../platform/use-keyboard';

/** How long the notice of what arrived stays, as on the Mac. */
export const SHOWN_MS = 8_000;
/** What the toolbar takes at the foot of the screen, which the notice stands over. */
const TOOLBAR = 62;

function Arrived({ here, noun, gender }: { here: string; noun: string; gender: Part['gender'] }) {
  const p = usePalette();
  const { came } = useCloud();
  const [gone, setGone] = useState(false);
  const fresh = came !== null && came.paths.includes(here) && Date.now() - came.at < SHOWN_MS;
  useEffect(() => {
    setGone(false);
    if (!came) return undefined;
    const timer = setTimeout(() => setGone(true), SHOWN_MS);
    return () => clearTimeout(timer);
  }, [came]);
  if (!fresh || gone || !came) return null;
  const title = fill(agree(es.cloud.arrived.title, gender), { noun, device: came.device });
  return (
    <View testID="write-arrived" accessibilityLiveRegion="polite" style={{ flexDirection: 'row', alignItems: 'center', gap: 8, marginBottom: 12 }}>
      <View style={{ flex: 1 }}>
        <Text style={{ fontSize: 15, lineHeight: 21, color: p.ink }}>{title}</Text>
        <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{es.cloud.arrived.body}</Text>
      </View>
      <IconButton name="x" label={es.cloud.arrived.close} color={p.ink2} onPress={() => setGone(true)} testID="write-arrived-close" />
    </View>
  );
}

/** «Dos versiones por decidir»: the way back to the two. */
function Waiting({ onPress }: { onPress: () => void }) {
  const p = usePalette();
  return (
    <Pressable testID="write-versions" accessibilityRole="button" accessibilityLabel={es.cloud.bar.questions} onPress={onPress} style={{ flexDirection: 'row', alignItems: 'center', alignSelf: 'flex-start', gap: 8, minHeight: 44 }}>
      <Icon name="git-compare" size={17} color={p.moss} />
      <Text style={{ fontSize: 15, fontWeight: '500', color: p.moss }}>{es.cloud.bar.questions}</Text>
    </Pressable>
  );
}

/** Under the title of the part. */
export function WriteCloud({ versions, part, noun, gender }: { versions: VersionsControl; part: string; noun: string; gender: Part['gender'] }) {
  const keyboard = useKeyboard();
  const { question, later, open, versions: drawn } = versions;
  // While she types no sheet comes over what she is writing: the line waits for her.
  const waits = question !== undefined && !drawn && (later || keyboard.shown);
  return (
    <>
      <Arrived here={part} noun={noun} gender={gender} />
      {waits ? <Waiting onPress={() => void open(question.id)} /> : null}
    </>
  );
}

/** Over the screen: the question, in a sheet on the iPhone and a card at the foot on the iPad, and the notice of her answer. */
export function VersionsAsked({ versions, wide }: { versions: VersionsControl; wide: boolean }) {
  const p = usePalette();
  const keyboard = useKeyboard();
  const { question, placed, later, kept, failed } = versions;
  const asking = question !== undefined && !versions.versions && !later && !keyboard.shown;
  const body = question ? (
    <QuestionBody
      key={question.id}
      row={wide}
      question={question}
      failed={failed}
      onAnswer={(answer) => void versions.answer(question, answer)}
      onDifferences={placed ? () => void versions.open(question.id) : undefined}
      onLater={placed ? undefined : () => versions.putOff(question.id)}
    />
  ) : null;
  return (
    <>
      {asking && wide ? (
        <View testID={`question-${question.id}`} style={{ position: 'absolute', left: 24, bottom: 24, width: 580, maxWidth: '90%', padding: 16, borderRadius: 14, backgroundColor: p.raised, borderWidth: 1, borderColor: p.line, boxShadow: `0 12px 32px -12px ${withAlpha(p.shadowRgb, 0.35)}` }}>
          {body}
        </View>
      ) : null}
      {asking && !wide ? (
        <Sheet testID={`question-${question.id}`} onClose={() => versions.putOff(question.id)}>
          {body}
        </Sheet>
      ) : null}
      {kept ? <UndoToast text={kept.words} undo={() => void versions.undo()} dismiss={versions.dismiss} lift={TOOLBAR} /> : null}
    </>
  );
}
