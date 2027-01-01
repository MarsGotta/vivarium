// What stands where a file of the material would be when it is only on the Mac (MovilLibre, «En otro dispositivo»).
import { fill } from '@ui/copy/es';
import { Text, View } from 'react-native';

import { elsewhere } from '../../copy/record-copy';
import { usePalette } from '../../theme/palette';
import { Icon } from '../../ui/Icon';
import { Card } from '../../ui/kit';

export function Elsewhere({ title }: { title: string }) {
  const p = usePalette();
  return (
    <Card testID="material-elsewhere" style={{ marginTop: 10, flexDirection: 'row', gap: 12 }}>
      <Icon name="laptop" size={22} color={p.ink3} />
      <View style={{ flex: 1 }}>
        <Text style={{ fontSize: 15, lineHeight: 20, fontWeight: '600', color: p.ink }}>{fill(elsewhere.title, { title })}</Text>
        <Text style={{ marginTop: 4, fontSize: 13, lineHeight: 18, color: p.ink2 }}>{elsewhere.why}</Text>
      </View>
    </Card>
  );
}
