import { MaterialView } from '../../features/material/Material';
import { tabs } from '../../copy/copy';
import { ReadFrame } from '../../features/roots/ReadFrame';
import { useWorkViews } from '../../space/use-work-views';
import { ListGaps } from '../../ui/skeletons';

export default function Screen() {
  const { views } = useWorkViews();
  return (
    <ReadFrame testID="canon" title={views?.materialName} from={tabs.ramas} paper gaps={<ListGaps />}>
      <MaterialView />
    </ReadFrame>
  );
}
