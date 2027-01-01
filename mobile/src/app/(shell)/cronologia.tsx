import { ChronologyScreen } from '../../features/story/Chronology';
import { roots as copy, tabs } from '../../copy/copy';
import { ReadFrame } from '../../features/roots/ReadFrame';
import { ListGaps } from '../../ui/skeletons';

export default function Screen() {
  return (
    <ReadFrame testID="cronologia" title={copy.chronologyTitle} from={tabs.ramas} paper gaps={<ListGaps />}>
      <ChronologyScreen />
    </ReadFrame>
  );
}
