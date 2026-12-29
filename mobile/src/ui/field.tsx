// The fields of the root and template sheets: a box that saves itself, and a row that writes on Enter.
import { createContext, useContext } from 'react';
import { Text, TextInput, View, type TextInputProps } from 'react-native';

import { usePalette } from '../theme/palette';
import { useAutosave } from './autosave';
import { prose } from './kit';

/** Whether a field stands on the grey ground of a grouped sheet, where the boards draw it white. */
export const OnGround = createContext(false);

export function Box({ style, ...props }: TextInputProps) {
  const p = usePalette();
  const ground = useContext(OnGround);
  return (
    <TextInput
      placeholderTextColor={p.ink3}
      {...props}
      style={[{ minHeight: 44, paddingHorizontal: 12, paddingVertical: 10, borderRadius: 10, backgroundColor: ground ? p.raised : p.sunk, fontSize: 17, color: p.ink }, style]}
    />
  );
}

interface SavedProps {
  readonly label: string;
  readonly written: string;
  readonly save: (words: string) => void;
  readonly placeholder?: string;
  readonly multiline?: boolean;
  readonly readOnly?: boolean;
  readonly autoFocus?: boolean;
  readonly serif?: boolean;
  /** Written straight on the card around it, with no box of its own. */
  readonly bare?: boolean;
  readonly testID?: string;
}

const BARE = { backgroundColor: 'transparent', paddingHorizontal: 0, paddingVertical: 0, borderRadius: 0 } as const;

export function SavedText({ label, written, save, placeholder, multiline, readOnly, autoFocus, serif, bare, testID }: SavedProps) {
  const field = useAutosave(written, save);
  return (
    <Box
      testID={testID}
      accessibilityLabel={label}
      value={field.text}
      onChangeText={field.type}
      onBlur={field.flush}
      onSubmitEditing={multiline ? undefined : field.flush}
      placeholder={placeholder}
      multiline={multiline}
      editable={!readOnly}
      autoFocus={autoFocus}
      style={[serif ? prose(false) : null, multiline ? { minHeight: 66, textAlignVertical: 'top' } : null, bare ? BARE : null]}
    />
  );
}

/** A word in grey over a field, and the note under it. */
export function Labelled({ label, note, children }: { label: string; note?: string; children: React.ReactNode }) {
  const p = usePalette();
  return (
    <View style={{ gap: 6, marginTop: 12 }}>
      <Text style={{ fontSize: 13, color: p.ink3, textTransform: 'uppercase', letterSpacing: 0.26 }}>{label}</Text>
      {children}
      {note ? <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{note}</Text> : null}
    </View>
  );
}
