import { MapScreen } from '../../features/story/maps/MapScreen';
import { roots as copy } from '../../copy/copy';
import { ReadFrame } from '../../features/roots/ReadFrame';
import { MapGaps } from '../../ui/skeletons';

export default function Screen() {
  return (
    <ReadFrame testID="mapa" title={copy.mapTitle} paper gaps={<MapGaps />}>
      <MapScreen />
    </ReadFrame>
  );
}
