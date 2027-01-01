// The lists of «Copia en la nube» as the iPad draws them (iPadCopia): her devices side by side, and the changes as one plain list
// with its day over each stretch, the one she is reading outlined.
import type { ComponentProps } from 'react';
import { Pressable, Text, View, useWindowDimensions } from 'react-native';
import type { ChangeRow } from '@ui/rules/cloud/cloud';
import { clockOf } from '@ui/rules/time';

import { usePalette } from '../../theme/palette';
import { Icon } from '../../ui/Icon';

type IconName = ComponentProps<typeof Icon>['name'];

/** The room one device asks for at the usual size of text. */
const COLUMN = 170;

/** A heading over its line. */
export function WideHeading({ children }: { children: string }) {
  const p = usePalette();
  return (
    <Text accessibilityRole="header" style={{ marginTop: 26, marginBottom: 8, paddingBottom: 10, borderBottomWidth: 1, borderBottomColor: p.line, fontSize: 17, fontWeight: '600', color: p.ink }}>
      {children}
    </Text>
  );
}

export function DeviceColumns({ devices }: { devices: readonly { id: string; icon: IconName; title: string; meta: string }[] }) {
  const p = usePalette();
  const { fontScale } = useWindowDimensions();
  return (
    <View testID="cloud-devices" style={{ flexDirection: 'row', flexWrap: 'wrap', columnGap: 16, rowGap: 12 }}>
      {devices.map((one) => (
        <View key={one.id} accessible style={{ flexGrow: 1, flexBasis: COLUMN * fontScale, flexDirection: 'row', alignItems: 'flex-start', gap: 14 }}>
          <Icon name={one.icon} size={18} color={p.ink3} />
          <View style={{ flex: 1 }}>
            <Text style={{ fontSize: 15, lineHeight: 20, fontWeight: '600', color: p.ink }}>{one.title}</Text>
            <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{one.meta}</Text>
          </View>
        </View>
      ))}
    </View>
  );
}

export function WideDay({ children }: { children: string }) {
  const p = usePalette();
  return <Text style={{ marginTop: 14, marginBottom: 6, fontSize: 14, color: p.ink3 }}>{children}</Text>;
}

export function WideChange({ row, detail, device, chosen, onPress }: { row: ChangeRow; detail: string; device: IconName; chosen: boolean; onPress: () => void }) {
  const p = usePalette();
  const time = clockOf(row.at).time;
  return (
    <Pressable
      testID={`change-${row.key}`}
      accessibilityRole="button"
      accessibilityState={{ selected: chosen }}
      accessibilityLabel={[row.title, detail, time].join(', ')}
      onPress={onPress}
      style={{ flexDirection: 'row', alignItems: 'flex-start', gap: 16, marginHorizontal: -16, paddingHorizontal: 16, paddingVertical: 12, minHeight: 56, borderRadius: 10, borderWidth: 1, borderColor: chosen ? p.line2 : 'transparent', backgroundColor: chosen ? p.raised : 'transparent' }}
    >
      <Icon name={row.icon as IconName} size={18} color={p.ink3} />
      <View style={{ flex: 1 }}>
        <Text style={{ fontSize: 15, lineHeight: 20, fontWeight: '600', color: p.ink }}>{row.title}</Text>
        <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{detail}</Text>
      </View>
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
        <Icon name={device} size={16} color={p.ink3} />
        <Text style={{ fontSize: 13, color: p.ink3 }}>{time}</Text>
      </View>
    </Pressable>
  );
}
