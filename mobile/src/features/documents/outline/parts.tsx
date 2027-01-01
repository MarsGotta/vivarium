// The small pieces the Escaleta's views share: a stop, the squares of its parts, the chip of who tells a chapter, the summary edited
// where it is and the choice of who narrates.
import { useRef, useState } from 'react';
import { Pressable, Text, TextInput, View } from 'react-native';
import type { OutlineState, OutlineUnit, OutlineView } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';
import { lineText } from '@ui/rules/documents/outline-edit';
import { shapeOf } from '@ui/rules/documents/outline-views';

import { toneIndex } from '../docs';
import { usePalette, withAlpha } from '../../../theme/palette';
import { Btn, prose } from '../../../ui/kit';
import { toneOf } from '../chrome';

const copy = es.outlineViews;

/** `.vm-dotn` and `.de-dot`: a stop numbered, full when published, ringed when it is being written, empty when it is to come. */
export function StopDot({ number, state, size }: { number: string; state: OutlineState; size: number }) {
  const p = usePalette();
  const shape = shapeOf(state);
  const pub = shape === 'pub';
  const bor = shape === 'bor';
  return (
    <View style={{ width: size, height: size, borderRadius: size / 2, borderWidth: 2, borderColor: pub || bor ? p.moss : p.line2, backgroundColor: pub ? p.moss : bor ? p.mossTint : p.paper, alignItems: 'center', justifyContent: 'center', boxShadow: bor ? `0 0 0 4px ${withAlpha(p.mossRgb, 0.16)}` : undefined }}>
      <Text style={{ fontSize: size > 20 ? 12 : 10, fontWeight: '600', color: pub ? p.onAccent : bor ? p.mossInk : p.ink3 }}>{number}</Text>
    </View>
  );
}

export function Squares({ states, size = 8 }: { states: readonly OutlineState[]; size?: number }) {
  const p = usePalette();
  return (
    <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 2, justifyContent: 'center' }}>
      {states.map((state, at) => {
        const shape = shapeOf(state);
        return (
          <View key={at} style={{ width: size, height: size, borderRadius: 2, borderWidth: 1.5, borderColor: shape === 'no' ? p.ink4 : p.ink3, backgroundColor: shape === 'pub' ? p.ink3 : 'transparent', overflow: 'hidden', flexDirection: 'row' }}>
            {shape === 'bor' ? <View style={{ width: '50%', height: '100%', backgroundColor: p.ink3 }} /> : null}
          </View>
        );
      })}
    </View>
  );
}

/** A chapter's chip, «7 · I», in the tone of who tells it. */
export function Cap({ text, tone }: { text: string; tone: number | null }) {
  const p = usePalette();
  const t = toneOf(p, toneIndex(tone));
  return (
    <View style={{ minHeight: 20, paddingHorizontal: 6, borderRadius: 4, justifyContent: 'center', backgroundColor: t.bg }}>
      <Text style={{ fontSize: 11, fontWeight: '500', color: t.ink }}>{text}</Text>
    </View>
  );
}

export function capText(label: string | null, narrator: string | null): string {
  return narrator ? fill(copy.joined, { a: label ?? '', b: narrator.slice(0, 1) }) : (label ?? '');
}

/** The summary of a unit as she writes it, with «Listo» and «Cancelar»; only a changed text is written. */
export function SummaryEditor({ unit, size = 15, onSave, onDone }: { unit: OutlineUnit; size?: number; onSave: (text: string) => void; onDone: () => void }) {
  const p = usePalette();
  const [draft, setDraft] = useState(lineText(unit));
  const ended = useRef(false);
  const end = (save: boolean) => {
    if (ended.current) return;
    ended.current = true;
    const text = draft.trim();
    if (save && text !== lineText(unit)) onSave(text);
    onDone();
  };
  return (
    <View style={{ gap: 8 }}>
      <TextInput
        testID="summary-field"
        accessibilityLabel={copy.summaryField}
        placeholder={copy.summaryPlaceholder}
        placeholderTextColor={p.ink3}
        value={draft}
        onChangeText={setDraft}
        onBlur={() => end(true)}
        multiline
        autoFocus
        style={[prose(false), { fontSize: size, lineHeight: Math.round(size * 1.45), color: p.ink, minHeight: 66, padding: 0, textAlignVertical: 'top' }]}
      />
      <View style={{ flexDirection: 'row', gap: 6 }}>
        <Btn small label={copy.done} onPress={() => end(true)} testID="summary-done" />
        <Btn small variant="quiet" label={copy.cancel} onPress={() => end(false)} testID="summary-cancel" />
      </View>
    </View>
  );
}

/** `about` says what the choice is of: a box of choices is not read as one. */
function Choice({ label, about, on, onPress, testID }: { label: string; about: string; on: boolean; onPress: () => void; testID: string }) {
  const p = usePalette();
  return (
    <Pressable
      testID={testID}
      accessibilityRole="button"
      accessibilityState={{ selected: on }}
      accessibilityHint={about}
      onPress={onPress}
      style={{ minHeight: 44, minWidth: 64, paddingHorizontal: 14, borderRadius: 10, alignItems: 'center', justifyContent: 'center', backgroundColor: on ? p.mossTint : p.sunk }}
    >
      <Text style={{ fontSize: 14, fontWeight: on ? '600' : '500', color: on ? p.mossInk : p.ink }}>{label}</Text>
    </Pressable>
  );
}

/**
 * Who narrates a unit: the work's narrators at hand, and «Otra persona…» with every character and a field to name one. It only changes
 * the outline: a part that has text is not touched.
 */
export function NarratorChoice({ view, unit, onPick }: { view: OutlineView; unit: OutlineUnit; onPick: (name: string) => void }) {
  const p = usePalette();
  const [other, setOther] = useState(false);
  const [typed, setTyped] = useState('');
  const narrators = view.narrators.map((one) => one.name);
  const shown = unit.narrator && !narrators.includes(unit.narrator) ? [...narrators, unit.narrator] : narrators;
  const pick = (name: string) => {
    setOther(false);
    if (name && name !== unit.narrator) onPick(name);
  };
  const about = fill(copy.narratorLabel, { unit: unit.title });
  return (
    <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 6, justifyContent: 'flex-end' }}>
      {shown.map((name) => (
        <Choice key={name} about={about} label={name} on={name === unit.narrator} onPress={() => pick(name)} testID={`narrator-${name}`} />
      ))}
      <Choice about={about} label={copy.otherPerson} on={other} onPress={() => setOther(!other)} testID="narrator-other" />
      {other ? (
        <View style={{ width: '100%', flexDirection: 'row', flexWrap: 'wrap', gap: 6, justifyContent: 'flex-end' }}>
          {view.people
            .filter((person) => !shown.includes(person.name))
            .map((person) => (
              <Choice key={person.root} about={about} label={person.name} on={false} onPress={() => pick(person.name)} testID={`narrator-${person.name}`} />
            ))}
          <TextInput
            testID="narrator-name"
            accessibilityLabel={copy.otherPersonLabel}
            placeholder={copy.otherPersonLabel}
            placeholderTextColor={p.ink3}
            value={typed}
            onChangeText={setTyped}
            onSubmitEditing={() => pick(typed.trim())}
            returnKeyType="done"
            style={{ width: '100%', minHeight: 44, paddingHorizontal: 12, borderRadius: 10, backgroundColor: p.sunk, color: p.ink, fontSize: 15 }}
          />
        </View>
      ) : null}
    </View>
  );
}
