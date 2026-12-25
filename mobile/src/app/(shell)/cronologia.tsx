import { ChronologyScreen } from '../../screens/Chronology';
import { roots as copy } from '../../model/copy';
import { ReadFrame } from '../../screens/ReadFrame';
import { ListGaps } from '../../ui/skeletons';

export default function Screen() {
  return (
    <ReadFrame testID="cronologia" title={copy.chronologyTitle} paper gaps={<ListGaps />}>
      <ChronologyScreen />
    </ReadFrame>
  );
}
