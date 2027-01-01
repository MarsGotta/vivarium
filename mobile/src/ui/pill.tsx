// The small round button of the cards.
import { Pressable, Text } from 'react-native';

import { usePalette } from '../theme/palette';

/** `.vm-btn[data-s="s"]`: a 36 point pill, ink, sunk or quiet. */
export function Pill({ label, variant, onPress, disabled, testID }: { label: string; variant: 'primary' | 'secondary' | 'quiet'; onPress?: () => void; disabled?: boolean; testID?: string }) {
  const p = usePalette();
  const fill = variant === 'primary' ? p.ink : variant === 'secondary' ? p.sunk : 'transparent';
  const ink = variant === 'primary' ? p.paper : variant === 'secondary' ? p.ink : p.moss;
  return (
    <Pressable
      testID={testID}
      accessibilityRole="button"
      accessibilityLabel={label}
      accessibilityState={{ disabled: disabled ?? !onPress }}
      disabled={disabled ?? !onPress}
      onPress={onPress}
      style={{ minHeight: 36, paddingHorizontal: 14, borderRadius: 18, backgroundColor: fill, alignItems: 'center', justifyContent: 'center', opacity: disabled ? 0.4 : 1 }}
    >
      <Text style={{ fontSize: 15, fontWeight: '600', color: ink }}>{label}</Text>
    </Pressable>
  );
}
