// Raíces and Cuaderno of this wave: the board's title bar, and nothing invented under it.
import { useWindowDimensions } from 'react-native';

import { shellFor } from '../model/layout';
import { tabs } from '../model/copy';
import { LargeTitle, NavBar, PhoneBody, PhoneScreen } from '../shell/phone';
import { Detail } from '../shell/wide';
import { View } from 'react-native';

export function TitleOnly({ name }: { name: 'raices' | 'cuaderno' }) {
  const { width } = useWindowDimensions();
  if (shellFor(width) === 'sidebar') {
    return (
      <Detail tone="paper" testID={name}>
        <View style={{ height: 50 }} />
      </Detail>
    );
  }
  return (
    <PhoneScreen testID={name}>
      <NavBar />
      <LargeTitle>{tabs[name]}</LargeTitle>
      <PhoneBody>{null}</PhoneBody>
    </PhoneScreen>
  );
}
