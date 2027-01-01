import { RootPage } from '../../features/roots/RootPage';
import { ReadFrame } from '../../features/roots/ReadFrame';
import { RootGaps } from '../../ui/skeletons';

export default function Screen() {
  return (
    <ReadFrame testID="raiz" gaps={<RootGaps />}>
      <RootPage />
    </ReadFrame>
  );
}
