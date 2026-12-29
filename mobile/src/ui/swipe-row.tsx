// A row she swipes to the left to take out: the row scrolls aside and shows the action. It is also an accessibility action.
import { useState, type ReactNode } from 'react';
import { Pressable, ScrollView, Text, View } from 'react-native';

import { usePalette } from '../theme/palette';

const WIDE = 96;

export function SwipeRow({ children, action, onPress, testID }: { children: ReactNode; action: string; onPress: () => void; testID?: string }) {
  const p = usePalette();
  const [width, setWidth] = useState(0);
  return (
    <View
      onLayout={(event) => setWidth(event.nativeEvent.layout.width)}
      accessibilityActions={[{ name: 'delete', label: action }]}
      onAccessibilityAction={(event) => (event.nativeEvent.actionName === 'delete' ? onPress() : undefined)}
    >
      <ScrollView horizontal showsHorizontalScrollIndicator={false} snapToOffsets={[0, WIDE]} decelerationRate="fast" keyboardShouldPersistTaps="handled" bounces={false}>
        <View style={{ width: width || undefined }}>{children}</View>
        <Pressable
          testID={testID}
          accessibilityRole="button"
          accessibilityLabel={action}
          onPress={onPress}
          style={{ width: WIDE, minHeight: 44, alignItems: 'center', justifyContent: 'center', backgroundColor: p.del }}
        >
          <Text style={{ fontSize: 15, fontWeight: '600', color: p.paper }}>{action}</Text>
        </Pressable>
      </ScrollView>
    </View>
  );
}
