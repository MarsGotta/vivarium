// The menu of a block she held (MovilLibre «Un bloque solo para ti»): «Solo para mí», ticked when she marked it, or «Que
// salga» for one that stays; «Añadir a una raíz» and «Eliminar».
import { Pressable, Text } from 'react-native';
import { addToRoot } from '@ui/copy/add-to-root';
import { es } from '@ui/copy/es';

import type { HeldBlock } from '../../../editor-web/protocol';
import { usePalette } from '../../theme/palette';
import { Icon } from '../../ui/Icon';
import { Sheet } from '../../ui/sheet';

interface Entry {
  readonly id: string;
  readonly label: string;
  readonly on?: boolean;
  readonly danger?: boolean;
  readonly press: () => void;
}

function entriesOf(block: HeldBlock, act: (act: 'release' | 'remove') => void, add: () => void): Entry[] {
  const release: Entry[] = block.release === null ? [] : [
    { id: 'release', label: block.release === 'kept' ? es.blocks.goesOut : es.blocks.onlyMe, on: block.release === 'onlyMe', press: () => act('release') },
  ];
  return [
    ...release,
    ...(block.words.trim() ? [{ id: 'root', label: addToRoot.menu, press: add }] : []),
    { id: 'remove', label: es.blocks.remove, danger: true, press: () => act('remove') },
  ];
}

export function BlockMenu({ block, onAct, onAddToRoot, onClose }: { block: HeldBlock | null; onAct: (act: 'release' | 'remove', index: number) => void; onAddToRoot: (words: string) => void; onClose: () => void }) {
  const p = usePalette();
  if (!block) return null;
  const entries = entriesOf(block, (act) => onAct(act, block.index), () => onAddToRoot(block.words));
  return (
    <Sheet onClose={onClose} testID="block-menu">
      {entries.map((entry, at) => (
        <Pressable
          key={entry.id}
          testID={`block-${entry.id}`}
          accessibilityRole="menuitem"
          accessibilityLabel={entry.label}
          accessibilityState={{ checked: entry.on ?? false }}
          onPress={() => {
            onClose();
            entry.press();
          }}
          style={{ minHeight: 46, flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', borderTopWidth: at ? 1 : 0, borderTopColor: p.line }}
        >
          <Text style={{ fontSize: 17, color: entry.danger ? p.del : p.ink }}>{entry.label}</Text>
          {entry.on ? <Icon name="check" size={18} color={p.moss} /> : null}
        </Pressable>
      ))}
    </Sheet>
  );
}
