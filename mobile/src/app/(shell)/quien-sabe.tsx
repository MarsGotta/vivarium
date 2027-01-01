import { discoveries } from '@ui/copy/discoveries';

import { tabs } from '../../copy/copy';
import { DiscoveriesScreen } from '../../features/story/discoveries/Discoveries';
import { ReadFrame } from '../../features/roots/ReadFrame';
import { ListGaps } from '../../ui/skeletons';

export default function Screen() {
  return (
    <ReadFrame testID="quien-sabe" title={discoveries.title} from={tabs.ramas} gaps={<ListGaps />}>
      <DiscoveriesScreen />
    </ReadFrame>
  );
}
