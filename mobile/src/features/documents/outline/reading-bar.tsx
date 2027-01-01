// The bar of a reading-order outline (LibreOrden): publishing the whole work, adding a station or a text, and under «⋯» the two
// other ways to see it, which its board does not draw.
import { bookCopy } from '@ui/copy/book';
import type { OutlineView } from '@engine/bindings';
import { useState } from 'react';
import { useWindowDimensions, View } from 'react-native';

import { useLaunchStep } from '../../../platform/launch-step';
import { useSpace } from '../../../space/space-context';
import { bookPhone, write } from '../../../copy/copy';
import { docCopy } from '../docs';
import { addStationLabel, addUnitLabel } from './outline';
import { addEither } from './reading-order';
import { BarButton } from '../../../shell/bar';
import { ActionMenu, type Action } from '../../../ui/action-menu';
import { useInsets } from '../../../ui/insets';
import { IconButton } from '../../../ui/kit';
import { PublishWork } from '../../publishing/PublishWork';

/** Whether the work comes out together, and so is read in order rather than walked by date. */
export function useReadingOrder(work: string): boolean {
  const { reading } = useSpace();
  return reading?.views[work]?.installments === false;
}

export function ReadingBar({ view, work, onBoard, onText, onAddStation, onAddUnit }: { view: OutlineView; work: string; onBoard: () => void; onText: () => void; onAddStation: () => void; onAddUnit: () => void }) {
  const { width } = useWindowDimensions();
  const wide = width >= 700;
  const insets = useInsets();
  const [menu, setMenu] = useState<'add' | 'more' | null>(null);
  const [publishing, setPublishing] = useState(false);
  useLaunchStep('publish-work', () => setPublishing(true));
  const adding: Action[] = [
    { label: addStationLabel(view), onPress: onAddStation, testID: 'add-station' },
    { label: addUnitLabel(view), onPress: onAddUnit, testID: 'add-text' },
  ];
  const publish: Action = { label: bookCopy.menu, onPress: () => setPublishing(true), testID: 'publish-work-menu' };
  const others: Action[] = [
    { label: docCopy.tablero, onPress: onBoard, testID: 'outline-board' },
    { label: docCopy.text, onPress: onText, testID: 'outline-text' },
  ];
  const more = <IconButton name="sliders-horizontal" label={write.more} onPress={() => setMenu('more')} testID="reading-more" />;
  return (
    <View style={{ flexDirection: 'row', alignItems: 'center' }}>
      {wide ? (
        <>
          <BarButton label={bookPhone.title} icon="book-open" onPress={publish.onPress} testID="publish-work-bar" />
          <BarButton label={addEither(view)} icon="plus" onPress={() => setMenu('add')} testID="reading-add" />
        </>
      ) : (
        <>
          {more}
          <IconButton name="plus" label={addEither(view)} onPress={() => setMenu('add')} testID="reading-add" />
        </>
      )}
      {wide ? more : null}
      {menu ? <ActionMenu at={{ x: width - 8, y: insets.top + 44 }} actions={menu === 'add' ? adding : wide ? others : [publish, ...others]} onClose={() => setMenu(null)} testID="reading-menu" /> : null}
      {publishing ? <PublishWork work={work} onClose={() => setPublishing(false)} /> : null}
    </View>
  );
}
