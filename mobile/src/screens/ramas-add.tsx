// The «+» of Ramas (iPhoneRamas, MovilLibre): a new text or a new branch at the top, and material brought into the open work.
import type { AddOption, AddedBranch } from '@engine/bindings';
import { es } from '@ui/copy/es';
import { newBranchLabel } from '@ui/rules/phrases';
import { router } from 'expo-router';
import { useState } from 'react';
import { Alert, useWindowDimensions } from 'react-native';

import { useLaunchStep } from '../lib/launch-step';
import { useSpace } from '../lib/space-context';
import { useSync } from '../lib/use-sync';
import { addPlaces } from '../model/add-places';
import { useInsets } from '../ui/insets';
import { ActionMenu } from '../ui/action-menu';
import { IconButton } from '../ui/kit';
import type { Spot } from '../ui/sheet';
import { MaterialAdd } from './material-add';

/** Writes the branch she picked and, when it is a text, opens it to be written. */
function useAddBranch(work: string): (option: AddOption) => void {
  const { space, reload } = useSpace();
  const sync = useSync();
  return (option) => {
    if (!space) return;
    try {
      const added = JSON.parse(space.addBranch(work, option.parent?.id, option.level?.id)) as AddedBranch;
      reload();
      sync.now('saved');
      if (option.parent) router.push({ pathname: '/escribir', params: { work, part: added.id } });
    } catch {
      Alert.alert(es.outlineViews.changeFailed);
    }
  };
}

export function AddToRamas({ around }: { around: string | null }) {
  const { reading, current } = useSpace();
  const view = current && reading ? reading.views[current.id] : undefined;
  const add = useAddBranch(current?.id ?? '');
  const { width } = useWindowDimensions();
  const insets = useInsets();
  const [menu, setMenu] = useState<Spot | null>(null);
  const [adding, setAdding] = useState(false);
  const actions = [
    ...addPlaces(view ?? { nodes: [] }, around).map((option) => ({ label: newBranchLabel(option), onPress: () => add(option), testID: option.parent ? 'add-text' : 'add-top' })),
    { label: es.material.add, onPress: () => setAdding(true), testID: 'add-material' },
  ];
  const open = () => setMenu({ x: width - 8, y: insets.top + 44 });
  useLaunchStep('ramas-add', open);
  return (
    <>
      <IconButton name="plus" label={es.material.add} onPress={open} testID="ramas-add" />
      {menu ? <ActionMenu at={menu} actions={actions} onClose={() => setMenu(null)} testID="ramas-menu" /> : null}
      {adding ? <MaterialAdd onClose={() => setAdding(false)} /> : null}
    </>
  );
}
