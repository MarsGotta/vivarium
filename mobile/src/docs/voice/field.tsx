// A text of her voice, edited where it is and saved by itself after a pause and when she leaves it. A text with formatting is only read
// here: a plain field would drop it, and her words are never rewritten that way.
import { useEffect, useRef, useState } from 'react';
import { Text, TextInput, View } from 'react-native';
import type { Block, BlockEdit } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';

import { fieldEdits, fieldRuns, fieldText } from '../../model/voice';
import { usePalette } from '../../theme/palette';
import { prose } from '../../ui/kit';

/** The pause without typing that saves a field, as the desktop's. */
const PAUSE_MS = 800;

export interface FieldProps {
  readonly label: string;
  readonly testID: string;
  readonly blocks: readonly Block[];
  readonly markdown: string;
  readonly placeholder?: string;
  readonly size?: number;
  readonly quiet?: boolean;
  /** Writes `edits` over `was`. Answers with what the file says now when it says something else, and with null otherwise. */
  readonly save: (edits: BlockEdit[], was: string) => { readonly changed: string } | null;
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

export function VoiceField({ label, testID, blocks, markdown, placeholder, size = 17, quiet, save }: FieldProps) {
  const p = usePalette();
  const color = quiet ? p.ink2 : p.ink;
  const text = fieldText(blocks);
  const [draft, setDraft] = useState(text ?? '');
  const [notice, setNotice] = useState<string | null>(null);
  const state = useRef({ draft: text ?? '', loaded: text ?? '', was: markdown, blocks, save, dirty: false });
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  state.current.save = save;

  // What changed from outside is shown only while nothing is being written here.
  useEffect(() => {
    const now = state.current;
    if (now.dirty || text === null) return;
    Object.assign(now, { draft: text, loaded: text, was: markdown, blocks });
    setDraft(text);
  }, [text, markdown, blocks]);

  const write = () => {
    if (timer.current) clearTimeout(timer.current);
    timer.current = null;
    const now = state.current;
    if (!now.dirty || now.draft === now.loaded) return;
    const refused = now.save(fieldEdits(now.blocks, now.draft), now.was);
    if (refused) {
      // Her words stay in the field; writing again puts them over what the file says now.
      now.was = refused.changed;
      setNotice(refused.changed ? fill(es.unsaved.changed, { text: refused.changed }) : es.unsaved.changedEmpty);
      return;
    }
    now.loaded = now.draft;
    now.dirty = false;
    setNotice(null);
  };
  const last = useRef(write);
  last.current = write;
  useEffect(() => () => last.current(), []);

  if (text === null) return <ReadOnly blocks={blocks} markdown={markdown} size={size} color={color} />;
  return (
    <View>
      <TextInput
        testID={testID}
        accessibilityLabel={label}
        placeholder={placeholder}
        placeholderTextColor={p.ink3}
        value={draft}
        multiline
        onChangeText={(value) => {
          setDraft(value);
          Object.assign(state.current, { draft: value, dirty: true });
          if (timer.current) clearTimeout(timer.current);
          timer.current = setTimeout(() => last.current(), PAUSE_MS);
        }}
        onBlur={() => last.current()}
        style={[prose(false), { fontSize: size, lineHeight: Math.round(size * 1.5), color, padding: 0, textAlignVertical: 'top' }]}
      />
      {notice ? <Text testID={`${testID}-changed`} accessibilityLiveRegion="polite" style={{ marginTop: 6, fontSize: 13, color: p.ink3 }}>{notice}</Text> : null}
    </View>
  );
}
