// What was just done, said at the foot, with «Deshacer» when it can be taken back.
import { es } from '@ui/copy/es';
import { useEffect } from 'react';
import { Pressable, Text, View } from 'react-native';

import { usePalette, withAlpha } from '../theme/palette';
import { useInsets } from './insets';

const STAYS = 10_000;

/** `lift` raises it over what stands at the foot of the screen. */
export function UndoToast({ text, undo, dismiss, lift = 0 }: { text: string; undo?: () => void; dismiss: () => void; lift?: number }) {
  const p = usePalette();
  const insets = useInsets();
  useEffect(() => {
    const timer = setTimeout(dismiss, STAYS);
    return () => clearTimeout(timer);
  }, [text, dismiss]);
  return (
    <View
      testID="toast"
      accessibilityRole="alert"
      accessibilityLiveRegion="polite"
      style={{ position: 'absolute', left: 16, right: 16, bottom: Math.max(insets.bottom, 16) + lift, flexDirection: 'row', alignItems: 'center', gap: 12, paddingHorizontal: 14, borderRadius: 12, minHeight: 48, backgroundColor: p.ink, boxShadow: `0 10px 24px -10px ${withAlpha(p.shadowRgb, 0.5)}` }}
    >
      <Text style={{ flex: 1, paddingVertical: 10, fontSize: 15, color: p.paper }}>{text}</Text>
      {undo ? (
        <Pressable testID="toast-undo" accessibilityRole="button" accessibilityLabel={es.templates.undo} onPress={undo} style={{ minHeight: 44, minWidth: 44, justifyContent: 'center' }}>
          <Text style={{ fontSize: 15, fontWeight: '700', color: p.paper }}>{es.templates.undo}</Text>
        </Pressable>
      ) : null}
    </View>
  );
}
