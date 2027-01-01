// «¿Quitar «…»?» (iPhoneNotaQuitar, iPadNotaQuitar): what goes and what stays, the Mac's own words.
import { Text, View } from 'react-native';
import { notes as copy } from '@ui/copy/notes';
import { fill } from '@ui/copy/es';

import { usePalette } from '../../../theme/palette';
import { Btn, prose } from '../../../ui/kit';
import { Dialog } from '../../../ui/sheet';

export function NoteQuestion({ title, talk, failed, onKept, onConfirmed }: { title: string; talk: boolean; failed: boolean; onKept: () => void; onConfirmed: () => void }) {
  const p = usePalette();
  return (
    <Dialog onClose={onKept} testID="note-question">
      <Text accessibilityRole="header" style={[prose(), { fontSize: 21, lineHeight: 28, color: p.ink }]}>{fill(copy.removeTitle, { title })}</Text>
      <Text style={{ marginTop: 8, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{talk ? copy.removeTalk : copy.removeNote}</Text>
      {failed ? <Text accessibilityLiveRegion="polite" style={{ marginTop: 8, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{copy.removeFailed}</Text> : null}
      <View style={{ flexDirection: 'row', justifyContent: 'flex-end', gap: 8, marginTop: 16 }}>
        <Btn small variant="secondary" label={copy.cancel} onPress={onKept} testID="note-keep" />
        <Btn small variant="danger" label={copy.remove} onPress={onConfirmed} testID="note-remove" />
      </View>
    </Dialog>
  );
}
