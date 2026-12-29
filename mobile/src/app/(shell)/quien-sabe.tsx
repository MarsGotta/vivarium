import { discoveries } from '@ui/copy/discoveries';

import { tabs } from '../../model/copy';
import { DiscoveriesScreen } from '../../screens/Discoveries';
import { ReadFrame } from '../../screens/ReadFrame';
import { ListGaps } from '../../ui/skeletons';

export default function Screen() {
  return (
    <ReadFrame testID="quien-sabe" title={discoveries.title} from={tabs.ramas} gaps={<ListGaps />}>
      <DiscoveriesScreen />
    </ReadFrame>
  );
}
