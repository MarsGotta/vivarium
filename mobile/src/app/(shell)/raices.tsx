import { useWindowDimensions } from 'react-native';

import { shellFor } from '../../model/layout';
import { PhoneRoots, RootsPage } from '../../screens/Roots';

export default function Screen() {
  const { width } = useWindowDimensions();
  return shellFor(width) === 'sidebar' ? <RootsPage /> : <PhoneRoots />;
}
