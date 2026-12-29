// «Cambiar el nombre»: the name in a field with «Cancelar» and «Guardar», and under it why it could not be changed. The Library's
// trees and the chat's conversations are renamed with it.
import { useState } from 'react';
import { Text, TextInput, View } from 'react-native';
import { es } from '@ui/copy/es';

import { usePalette } from '../theme/palette';
import { Btn, prose } from './kit';
import { Dialog } from './sheet';

/** `save` answers why the name could not be changed, or nothing once it is; the dialog closes then, and only then. */
export function NameDialog({ title, label, from, save, close, confirm = es.bringIn.save }: { title: string; label: string; from: string; save: (name: string) => string | null | Promise<string | null>; close: () => void; confirm?: string }) {
  const p = usePalette();
  const [name, setName] = useState(from);
  const [why, setWhy] = useState<string | null>(null);
  const ended = (failed: string | null) => (failed === null ? close() : setWhy(failed));
  const send = () => {
    const answer = save(name);
    if (answer instanceof Promise) void answer.then(ended);
    else ended(answer);
  };
  return (
    <Dialog onClose={close} testID="rename-dialog">
      <Text accessibilityRole="header" style={{ marginBottom: 10, fontSize: 17, fontWeight: '600', color: p.ink }}>
        {title}
      </Text>
      <TextInput
        testID="rename-field"
        accessibilityLabel={label}
        value={name}
        onChangeText={setName}
        onSubmitEditing={send}
        autoFocus
        returnKeyType="done"
        style={[prose(), { minHeight: 44, paddingHorizontal: 12, borderRadius: 8, borderWidth: 1, borderColor: p.line2, fontSize: 19, color: p.ink }]}
      />
      {why ? (
        <Text accessibilityRole="alert" style={{ marginTop: 6, fontSize: 13, lineHeight: 18, color: p.ink }}>
          {why}
        </Text>
      ) : null}
      <View style={{ flexDirection: 'row', justifyContent: 'flex-end', gap: 8, marginTop: 14 }}>
        <Btn small variant="quiet" label={es.bringIn.cancel} onPress={close} testID="rename-cancel" />
        <Btn small label={confirm} onPress={send} testID="rename-save" />
      </View>
    </Dialog>
  );
}
