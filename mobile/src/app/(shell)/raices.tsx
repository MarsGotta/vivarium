import { useWindowDimensions } from 'react-native';

import { shellFor } from '../../model/layout';
import { PhoneRoots } from '../../screens/Roots';
import { TitleOnly } from '../../screens/TitleOnly';

export default function Screen() {
  const { width } = useWindowDimensions();
  return shellFor(width) === 'sidebar' ? <TitleOnly name="raices" /> : <PhoneRoots />;
}
