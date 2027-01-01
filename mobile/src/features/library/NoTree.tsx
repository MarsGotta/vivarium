// What Ramas, Raíces and Cuaderno say while the space has no trees: they are about the open one, and without it they would be blank.
import { router } from 'expo-router';
import { View } from 'react-native';

import { useSpace } from '../../space/space-context';
import { library } from '../../copy/copy';
import { Btn } from '../../ui/kit';
import { EmptyLibrary, FirstCopy, useFirstCopyLine } from './Library';

export function NoTree() {
  const { reading, failure, current } = useSpace();
  const copying = useFirstCopyLine();
  if (current || (!reading && !failure)) return null;
  return (
    <View testID="no-tree" style={{ alignItems: 'center' }}>
      {copying ? <FirstCopy line={copying} /> : <EmptyLibrary wide={false} />}
      <Btn small variant="secondary" label={library.go} onPress={() => router.push('/biblioteca')} testID="no-tree-library" />
    </View>
  );
}
