import { ChronologyScreen } from '../../screens/Chronology';
import { roots as copy, tabs } from '../../model/copy';
import { ReadFrame } from '../../screens/ReadFrame';
import { ListGaps } from '../../ui/skeletons';

export default function Screen() {
  return (
    <ReadFrame testID="cronologia" title={copy.chronologyTitle} from={tabs.ramas} paper gaps={<ListGaps />}>
      <ChronologyScreen />
    </ReadFrame>
  );
}
