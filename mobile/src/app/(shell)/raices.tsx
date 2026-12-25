import { useWindowDimensions } from 'react-native';

import { shellFor } from '../../model/layout';
import { PhoneRoots, PhoneRootsGaps, RootsPage } from '../../screens/Roots';
import { AfterPaint } from '../../ui/skeletons';

export default function Screen() {
  const { width } = useWindowDimensions();
  if (shellFor(width) === 'sidebar') return <RootsPage />;
  return (
    <AfterPaint gaps={<PhoneRootsGaps />}>
      <PhoneRoots />
    </AfterPaint>
  );
}
