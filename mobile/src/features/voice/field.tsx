// A text of her voice, edited where it is and saved by itself after a pause and when she leaves it. What could not be written is held
// on the device and is in the field again when she comes back. A text with formatting is only read here: a plain field would drop it,
// and her words are never rewritten that way.
import { useEffect, useEffectEvent, useRef, useState } from 'react';
import { Text, TextInput, View } from 'react-native';
import type { Block, BlockEdit } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';
import type { fieldOutcome } from '@ui/rules/voice/voice';

import { fieldEdits, fieldRuns, fieldText } from './voice-model';
import { dropField, heldField, holdField, type FieldPlace } from '../../space/held-voice';
import { useSpace } from '../../space/space-context';
import { usePalette } from '../../theme/palette';
import { prose } from '../../ui/kit';

/** The pause without typing that saves a field, as the desktop's. */
const PAUSE_MS = 800;

export interface FieldProps {
  /** Which text this is, as what waits for it is held. */
  readonly field: string;
  readonly label: string;
  readonly testID: string;
  readonly blocks: readonly Block[];
  readonly markdown: string;
  readonly placeholder?: string;
  readonly size?: number;
  readonly quiet?: boolean;
  /** Writes `edits` over `was`, and answers as `fieldOutcome` does. */
  readonly save: (edits: BlockEdit[], was: string) => ReturnType<typeof fieldOutcome>;
}

function ReadOnly({ blocks, markdown, size, color }: { blocks: readonly Block[]; markdown: string; size: number; color: string }) {
  return (
    <View style={{ gap: 6 }}>
      {fieldRuns(blocks, markdown).map((runs, at) => (
        <Text key={at} style={[prose(false), { fontSize: size, lineHeight: Math.round(size * 1.5), color }]}>
          {runs.map((run, index) => (
            <Text key={index} style={{ fontWeight: run.bold ? '700' : undefined, fontStyle: run.italic ? 'italic' : 'normal' }}>
              {run.text}
            </Text>
          ))}
        </Text>
      ))}
    </View>
  );
}

const changedNotice = (now: string): string => (now ? fill(es.unsaved.changed, { text: now }) : es.unsaved.changedEmpty);

/** What the field holds while she writes, beside what it was read from. */
interface Writing {
  draft: string;
  loaded: string;
  was: string;
  blocks: readonly Block[];
  dirty: boolean;
  /** Nothing is written until she types: the file says something else than what she wrote over, or cannot be edited here. */
  waits: boolean;
  /** Where her words are held on the device, when they are. */
  held: FieldPlace | null;
}

/** Writes what the field holds, or keeps it on the device when it cannot be; answers with what to say of it, null for nothing. */
function writeDown(now: Writing, place: FieldPlace, save: FieldProps['save']): { notice: string | null } | null {
  if (!now.dirty || now.waits) return null;
  const done = now.draft === now.loaded ? { blocks: now.blocks, was: now.was } : save(fieldEdits(now.blocks, now.draft), now.was);
  if (done && !('changed' in done)) {
    Object.assign(now, { loaded: now.draft, was: done.was, blocks: done.blocks, dirty: false });
    if (now.held) dropField(now.held);
    now.held = null;
    return { notice: null };
  }
  // Her words stay in the field; writing again puts them over what the file says now.
  if (done) Object.assign(now, { was: done.changed.was, blocks: done.changed.blocks, waits: true });
  holdField({ ...place, text: now.draft, over: done ? null : now.was });
  now.held = place;
  return done ? { notice: changedNotice(now.was) } : null;
}

/** The text of a field while she writes it: saved after a pause and when she leaves it, and held on the device while no file has it. */
function useWriting({ field, blocks, markdown, save }: FieldProps) {
  const { space } = useSpace();
  const place = { space: space?.linkedSpace?.() ?? null, field };
  const text = fieldText(blocks);
  const [kept] = useState(() => heldField(place));
  const [told] = useState(() => kept !== null && kept.over !== markdown);
  const [draft, setDraft] = useState(kept?.text ?? text ?? '');
  const [notice, setNotice] = useState(told ? changedNotice(markdown) : null);
  const state = useRef<Writing>({ draft, loaded: text ?? '', was: markdown, blocks, dirty: kept !== null, waits: told || text === null, held: kept && place });
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);

  // What changed from outside is shown only while nothing is being written here.
  useEffect(() => {
    const now = state.current;
    if (now.dirty || text === null) return;
    Object.assign(now, { draft: text, loaded: text, was: markdown, blocks, waits: false });
    setDraft(text);
  }, [text, markdown, blocks]);

  const write = () => {
    if (timer.current) clearTimeout(timer.current);
    timer.current = null;
    const said = writeDown(state.current, place, save);
    if (said) setNotice(said.notice);
  };
  const last = useRef(write);
  last.current = write;
  const later = () => {
    if (timer.current) clearTimeout(timer.current);
    timer.current = setTimeout(() => last.current(), PAUSE_MS);
  };
  // What waited on the device is tried again as the field is drawn, and what waits here as she leaves it.
  const tryAgain = useEffectEvent(() => {
    if (kept) later();
  });
  useEffect(() => {
    tryAgain();
    return () => last.current();
  }, []);
  const type = (value: string) => {
    setDraft(value);
    Object.assign(state.current, { draft: value, dirty: true, waits: false });
    later();
  };
  return { text, kept, draft, notice, type, leave: () => last.current() };
}

export function VoiceField(props: FieldProps) {
  const { label, testID, blocks, markdown, placeholder, size = 17, quiet } = props;
  const p = usePalette();
  const color = quiet ? p.ink2 : p.ink;
  const { text, kept, draft, notice, type, leave } = useWriting(props);
  if (text === null) {
    return (
      <View style={{ gap: 6 }}>
        <ReadOnly blocks={blocks} markdown={markdown} size={size} color={color} />
        {kept ? <Text selectable style={[prose(false), { fontSize: size, color: p.ink3 }]}>{kept.text}</Text> : null}
      </View>
    );
  }
  return (
    <View>
      <TextInput
        testID={testID}
        accessibilityLabel={label}
        placeholder={placeholder}
        placeholderTextColor={p.ink3}
        value={draft}
        multiline
        onChangeText={type}
        onBlur={leave}
        style={[prose(false), { fontSize: size, lineHeight: Math.round(size * 1.5), color, padding: 0, textAlignVertical: 'top' }]}
      />
      {notice ? <Text testID={`${testID}-changed`} accessibilityLiveRegion="polite" style={{ marginTop: 6, fontSize: 13, color: p.ink3 }}>{notice}</Text> : null}
    </View>
  );
}
