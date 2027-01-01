import { useLocalSearchParams } from 'expo-router';

import { ReadFrame } from '../../features/roots/ReadFrame';
import { PhoneType } from '../../features/roots/Roots';
import { RowsGaps } from '../../ui/skeletons';

export default function Screen() {
  const { type } = useLocalSearchParams<{ type?: string }>();
  return (
    <ReadFrame testID="tipo" gaps={<RowsGaps count={6} titled />}>
      <PhoneType type={type ?? ''} />
    </ReadFrame>
  );
}
