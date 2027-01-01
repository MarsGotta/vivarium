// The levels of a tree as she types them (iPhoneAjustesArbol, MovilLibre): the name, the plural and «el» or «la». A level
// slides to the left to be taken away, which VoiceOver offers among the actions of its name; the last one stays.
import { useState } from 'react';
import { Pressable, ScrollView, Text, TextInput, View } from 'react-native';
import { es, fill } from '@ui/copy/es';
import { LEVEL_LIMIT, named, repeated, type LevelDraft } from '@ui/rules/tree/level-form';

import { usePalette } from '../../../theme/palette';
import { Icon } from '../../../ui/Icon';
import { Foot, Group } from '../../../ui/kit';

const SLIDE = 96;

export interface LevelRowsProps {
  readonly levels: readonly LevelDraft[];
  readonly onChange: (levels: readonly LevelDraft[]) => void;
  /** She is done with what she was writing. */
  readonly onCommit?: (() => void) | undefined;
  readonly onAdd: () => void;
  readonly onRemove: (at: number) => void;
  readonly addLabel?: string;
  /** «Con mis palabras» opens the keyboard in the first name. */
  readonly focus?: boolean;
}

interface FieldProps {
  readonly value: string;
  readonly label: string;
  readonly placeholder: string;
  readonly onText: (text: string) => void;
  readonly onDone: (() => void) | undefined;
  readonly focus?: boolean | undefined;
  readonly testID: string;
  readonly onRemove?: (() => void) | undefined;
}

function Field({ value, label, placeholder, onText, onDone, focus, testID, onRemove }: FieldProps) {
  const p = usePalette();
  return (
    <TextInput
      testID={testID}
      accessibilityLabel={label}
      accessibilityActions={onRemove ? [{ name: 'remove', label: es.levels.remove }] : undefined}
      onAccessibilityAction={(event) => event.nativeEvent.actionName === 'remove' && onRemove?.()}
      value={value}
      placeholder={placeholder}
      placeholderTextColor={p.ink4}
      autoFocus={focus}
      returnKeyType="done"
      maxFontSizeMultiplier={1.4}
      onChangeText={onText}
      onEndEditing={onDone}
      style={{ flex: 1, minWidth: 0, height: 36, paddingHorizontal: 12, borderRadius: 8, backgroundColor: p.sunk, fontSize: 17, color: p.ink }}
    />
  );
}

function Gender({ level, at, pick }: { level: LevelDraft; at: number; pick: (gender: 'masculine' | 'feminine') => void }) {
  const p = usePalette();
  return (
    <View accessibilityLabel={es.levels.says} style={{ flexDirection: 'row', padding: 2, borderRadius: 9, backgroundColor: p.sunk }}>
      {(['masculine', 'feminine'] as const).map((gender) => {
        const on = level.gender === gender;
        const word = gender === 'masculine' ? es.levels.el : es.levels.la;
        return (
          <Pressable
            key={gender}
            testID={`level-${at}-${gender}`}
            accessibilityRole="button"
            accessibilityLabel={word}
            accessibilityState={{ selected: on }}
            onPress={() => pick(gender)}
            hitSlop={{ top: 6, bottom: 6 }}
            style={{ width: 40, height: 32, borderRadius: 7, alignItems: 'center', justifyContent: 'center', backgroundColor: on ? p.raised : 'transparent' }}
          >
            <Text maxFontSizeMultiplier={1.2} style={{ fontSize: 15, fontWeight: on ? '600' : '400', color: p.ink }}>{word}</Text>
          </Pressable>
        );
      })}
    </View>
  );
}

function LevelRow({ level, at, props, separator }: { level: LevelDraft; at: number; props: LevelRowsProps; /** `Group` hands it to its rows. */ separator?: number | undefined }) {
  const p = usePalette();
  const [width, setWidth] = useState(0);
  const set = (next: LevelDraft) => props.onChange(props.levels.map((one, place) => (place === at ? next : one)));
  const remove = props.levels.length > 1 ? () => props.onRemove(at) : undefined;
  const fields = (
    <View style={{ width: width || undefined, flexDirection: 'row', alignItems: 'center', gap: 8, paddingVertical: 10, paddingHorizontal: 12 }}>
      <Field testID={`level-${at}-name`} value={level.singular} label={es.levels.name} placeholder={es.levels.example} focus={props.focus && at === 0} onText={(text) => set(named(level, text))} onDone={props.onCommit} onRemove={remove} />
      <Field testID={`level-${at}-plural`} value={level.plural} label={es.levels.plural} placeholder={es.levels.examples} onText={(plural) => set({ ...level, plural, proposed: false })} onDone={props.onCommit} />
      <Gender level={level} at={at} pick={(gender) => (set({ ...level, gender, proposed: false }), props.onCommit?.())} />
    </View>
  );
  return (
    <View onLayout={(event) => setWidth(event.nativeEvent.layout.width)}>
      {separator === undefined ? null : <View style={{ height: 1, backgroundColor: p.line }} />}
      {remove && width > 0 ? (
        <ScrollView horizontal bounces={false} showsHorizontalScrollIndicator={false} snapToOffsets={[0, SLIDE]} decelerationRate="fast" keyboardShouldPersistTaps="handled">
          {fields}
          <Pressable testID={`level-${at}-remove`} accessibilityRole="button" accessibilityLabel={es.levels.remove} onPress={remove} style={{ width: SLIDE, alignItems: 'center', justifyContent: 'center', backgroundColor: p.del }}>
            <Icon name="trash-2" size={20} color={p.paper} />
          </Pressable>
        </ScrollView>
      ) : (
        fields
      )}
    </View>
  );
}

export function LevelRows(props: LevelRowsProps) {
  const p = usePalette();
  const again = repeated(props.levels);
  return (
    <View>
      <Group testID="levels">
        {props.levels.map((level, at) => (
          <LevelRow key={at} {...{ level, at, props }} />
        ))}
      </Group>
      {again === null ? null : <Foot>{fill(es.levels.taken, { name: again })}</Foot>}
      {props.levels.length < LEVEL_LIMIT ? (
        <Pressable testID="level-add" accessibilityRole="button" onPress={props.onAdd} style={{ minHeight: 44, flexDirection: 'row', alignItems: 'center', gap: 8, paddingHorizontal: 8 }}>
          <Icon name="plus" size={18} color={p.moss} />
          <Text style={{ fontSize: 17, color: p.moss }}>{props.addLabel ?? es.levels.add}</Text>
        </Pressable>
      ) : null}
    </View>
  );
}
