// The menu of a ⋯ (iPhoneGuardarNota, MovilBuscarNotas «Menú de una nota»): rows of 46 with an icon and its words, where she
// touched. What cannot be taken back is in the colour of a removal.
import { Pressable, Text, View } from 'react-native';

import { usePalette } from '../theme/palette';
import { Icon } from './Icon';
import { Menu, type Spot } from './sheet';

export interface Action {
  readonly label: string;
  readonly icon?: string;
  readonly danger?: boolean;
  readonly disabled?: boolean;
  readonly onPress: () => void;
  readonly testID: string;
}

export function ActionMenu({ at, wide = 300, actions, onClose, testID }: { at: Spot; wide?: number; actions: readonly Action[]; onClose: () => void; testID: string }) {
  const p = usePalette();
  return (
    <Menu at={at} wide={wide} onClose={onClose} testID={testID}>
      {actions.map((action, index) => {
        const ink = action.danger ? p.del : p.ink;
        return (
          <View key={action.label} style={index ? { borderTopWidth: 1, borderTopColor: p.line } : undefined}>
            <Pressable
              testID={action.testID}
              accessibilityRole="menuitem"
              accessibilityLabel={action.label}
              accessibilityState={{ disabled: action.disabled ?? false }}
              disabled={action.disabled}
              onPress={() => {
                onClose();
                action.onPress();
              }}
              style={{ minHeight: 46, flexDirection: 'row', alignItems: 'center', gap: 12, paddingHorizontal: 12, opacity: action.disabled ? 0.4 : 1 }}
            >
              {action.icon ? <Icon name={action.icon} size={18} color={ink} /> : null}
              <Text style={{ flex: 1, fontSize: 17, color: ink }}>{action.label}</Text>
            </Pressable>
          </View>
        );
      })}
    </Menu>
  );
}
