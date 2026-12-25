import { RootPage } from '../../screens/RootPage';
import { ReadFrame } from '../../screens/ReadFrame';
import { RootGaps } from '../../ui/skeletons';

export default function Screen() {
  return (
    <ReadFrame testID="raiz" gaps={<RootGaps />}>
      <RootPage />
    </ReadFrame>
  );
}
