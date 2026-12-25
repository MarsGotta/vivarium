import { WhoKnowsScreen } from '../../screens/WhoKnows';
import { ReadFrame } from '../../screens/ReadFrame';
import { es } from '@ui/copy/es';
import { ListGaps } from '../../ui/skeletons';

export default function Screen() {
  return (
    <ReadFrame testID="quien-sabe" title={es.whoKnows.title} gaps={<ListGaps />}>
      <WhoKnowsScreen />
    </ReadFrame>
  );
}
