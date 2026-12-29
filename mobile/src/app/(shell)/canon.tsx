import { MaterialView } from '../../screens/Material';
import { tabs } from '../../model/copy';
import { ReadFrame } from '../../screens/ReadFrame';
import { useWorkViews } from '../../screens/Vistas';
import { ListGaps } from '../../ui/skeletons';

export default function Screen() {
  const { views } = useWorkViews();
  return (
    <ReadFrame testID="canon" title={views?.materialName} from={tabs.ramas} paper gaps={<ListGaps />}>
      <MaterialView />
    </ReadFrame>
  );
}
