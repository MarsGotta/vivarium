import { Templates } from '../../features/roots/templates/Templates';
import { ReadFrame } from '../../features/roots/ReadFrame';
import { RootGaps } from '../../ui/skeletons';

export default function Screen() {
  return (
    <ReadFrame testID="plantillas" gaps={<RootGaps />}>
      <Templates />
    </ReadFrame>
  );
}
