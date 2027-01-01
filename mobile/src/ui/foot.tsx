// What is said over the foot of the screen, never moving what is under it: above the tools or the tabs of the iPhone, and at the left
// on the iPad. Each notice is a card with a title, a line and the things it is about; two of them stand one over the other.
import type { ReactNode } from 'react';
import { Animated, Pressable, Text, View, useWindowDimensions } from 'react-native';

import { shellFor } from '../platform/layout';
import { useKeyboard } from '../platform/use-keyboard';
import { usePalette, withAlpha } from '../theme/palette';
import { Icon } from './Icon';
import { useInsets } from './insets';
import { IconButton } from './kit';

/** Above the tools or the tabs of the iPhone. */
const OVER_TOOLS = 70;

export function OverFoot({ children }: { children: ReactNode }) {
  const insets = useInsets();
  const { width } = useWindowDimensions();
  const wide = shellFor(width) === 'sidebar';
  const keyboard = useKeyboard();
  const bottom = keyboard.shown ? Animated.add(keyboard.height, 56) : wide ? Math.max(insets.bottom, 12) : insets.bottom + OVER_TOOLS;
  return (
    <Animated.View pointerEvents="box-none" style={{ position: 'absolute', bottom, left: 12, gap: 8, ...(wide ? { width: 360 } : { right: 12 }) }}>
      {children}
    </Animated.View>
  );
}

/** The card of a notice, over what is under it. */
export function useRaised() {
  const p = usePalette();
  return { borderRadius: 16, backgroundColor: p.raised, boxShadow: `0 8px 30px -8px ${withAlpha(p.shadowRgb, 0.35)}` };
}

interface NoticeProps {
  /** What the region is, for a screen reader. */
  readonly region: string;
  readonly title: string;
  readonly body: string;
  readonly close: string;
  readonly onClose: () => void;
  readonly testID: string;
  readonly children: ReactNode;
}

export function FootNotice({ region, title, body, close, onClose, testID, children }: NoticeProps) {
  const p = usePalette();
  return (
    <View testID={testID} accessibilityLiveRegion="polite" accessibilityLabel={region} style={useRaised()}>
      <View style={{ flexDirection: 'row', alignItems: 'flex-start', gap: 8, paddingTop: 12, paddingRight: 4, paddingBottom: 10, paddingLeft: 16 }}>
        <View style={{ flex: 1 }}>
          <Text accessibilityRole="header" style={{ fontSize: 15, lineHeight: 21, fontWeight: '600', color: p.ink }}>{title}</Text>
          <Text style={{ fontSize: 14, lineHeight: 19, color: p.ink2 }}>{body}</Text>
        </View>
        <IconButton name="x" label={close} onPress={onClose} testID={`${testID}-close`} />
      </View>
      {children}
    </View>
  );
}

interface RowProps {
  readonly icon: string;
  readonly name: string;
  /** What is said beside the name. */
  readonly state?: string;
  /** Opens it; a row without this one has nothing to open on this device. */
  readonly onPress?: (() => void) | undefined;
  readonly testID: string;
}

/** One of the things a notice is about, which opens with a tap. */
export function FootRow({ icon, name, state, onPress, testID }: RowProps) {
  const p = usePalette();
  return (
    <Pressable
      testID={testID}
      accessibilityRole={onPress ? 'button' : undefined}
      accessibilityLabel={[name, state].filter(Boolean).join(', ')}
      onPress={onPress}
      style={{ flexDirection: 'row', alignItems: 'center', gap: 10, minHeight: 46, paddingHorizontal: 16, borderTopWidth: 1, borderTopColor: p.line }}
    >
      <FootName icon={icon} name={name} state={state} />
      {onPress ? <Icon name="chevron-right" size={16} color={p.ink3} /> : null}
    </Pressable>
  );
}

/** The icon and the name of a row. */
export function FootName({ icon, name, state }: Pick<RowProps, 'icon' | 'name' | 'state'>) {
  const p = usePalette();
  return (
    <>
      <Icon name={icon} size={18} color={p.ink3} />
      <Text style={{ flex: 1, fontSize: 15, lineHeight: 21, color: p.ink }}>
        {name} {state ? <Text style={{ fontSize: 13, color: p.ink2 }}>{state}</Text> : null}
      </Text>
    </>
  );
}
