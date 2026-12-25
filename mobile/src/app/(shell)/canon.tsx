import { CanonScreen } from '../../screens/Canon';
import { roots as copy } from '../../model/copy';
import { ReadFrame } from '../../screens/ReadFrame';
import { ListGaps } from '../../ui/skeletons';

export default function Screen() {
  return (
    <ReadFrame testID="canon" title={copy.canonTitle} paper gaps={<ListGaps />}>
      <CanonScreen />
    </ReadFrame>
  );
}
