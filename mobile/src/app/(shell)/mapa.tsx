import { MapScreen } from '../../screens/MapScreen';
import { roots as copy } from '../../model/copy';
import { ReadFrame } from '../../screens/ReadFrame';
import { MapGaps } from '../../ui/skeletons';

export default function Screen() {
  return (
    <ReadFrame testID="mapa" title={copy.mapTitle} paper gaps={<MapGaps />}>
      <MapScreen />
    </ReadFrame>
  );
}
