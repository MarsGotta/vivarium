import { Templates } from '../../screens/Templates';
import { ReadFrame } from '../../screens/ReadFrame';
import { RootGaps } from '../../ui/skeletons';

export default function Screen() {
  return (
    <ReadFrame testID="plantillas" gaps={<RootGaps />}>
      <Templates />
    </ReadFrame>
  );
}
