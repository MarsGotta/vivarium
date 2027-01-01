// What the views of «Descubrimientos» share: the round mark of a person, the notice with its «Deshacer», the row a finger can
// slide, and the chips that say whom she looks at.
import { useMemo, useRef, useState, type ReactNode } from 'react';
import { Animated, PanResponder, Pressable, ScrollView, Text, View } from 'react-native';
import type { Circle } from '@ui/rules/story/discoveries';

import type { Notice } from './use-discoveries';
import { usePalette } from '../../../theme/palette';
import { Icon } from '../../../ui/Icon';

/** `.vv-ini`: initials, or the book of who reads; a dashed ring when it has no part, a plain one while it is to come. */
export function Ini({ circle, size = 30 }: { circle: Circle; size?: number }) {
  const p = usePalette();
  const done = circle.tone === 'done';
  return (
    <View style={{ width: size, height: size, borderRadius: size / 2, alignItems: 'center', justifyContent: 'center', backgroundColor: done ? p.mossTint : p.raised, borderWidth: done ? 0 : 1.5, borderColor: circle.tone === 'open' ? p.ink3 : p.line2, borderStyle: circle.tone === 'open' ? 'dashed' : 'solid' }}>
      {circle.reader ? <Icon name="book-open" size={size / 2} color={done ? p.mossInk : p.ink2} /> : (
        <Text maxFontSizeMultiplier={1.2} style={{ fontSize: size / 2.8, fontWeight: '600', color: done ? p.mossInk : p.ink2 }}>{circle.text}</Text>
      )}
    </View>
  );
}

/** A quiet link with a target of 44 points. */
export function Link({ label, onPress, testID, strong }: { label: string; onPress: () => void; testID?: string; strong?: boolean }) {
  const p = usePalette();
  return (
    <Pressable testID={testID} accessibilityRole="button" accessibilityLabel={label} onPress={onPress} style={{ minHeight: 44, justifyContent: 'center', alignSelf: 'flex-start' }}>
      <Text style={{ fontSize: 15, fontWeight: strong ? '600' : '400', color: p.moss }}>{label}</Text>
    </Pressable>
  );
}

export function Toast({ notice, onSecond }: { notice: Notice; onSecond: () => void }) {
  const p = usePalette();
  const press = (label: string, onPress: () => void, testID: string) => (
    <Pressable testID={testID} accessibilityRole="button" accessibilityLabel={label} onPress={onPress} style={{ minHeight: 44, justifyContent: 'center', paddingHorizontal: 8 }}>
      <Text style={{ fontSize: 15, fontWeight: '600', color: p.window }}>{label}</Text>
    </Pressable>
  );
  return (
    <View testID="discovery-notice" accessibilityLiveRegion="polite" style={{ flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', minHeight: 48, paddingLeft: 14, paddingRight: 6, borderRadius: 14, backgroundColor: p.ink }}>
      <Text style={{ flexGrow: 1, flexShrink: 1, paddingVertical: 8, fontSize: 15, color: p.window }}>{notice.text}</Text>
      {notice.action ? press(notice.action, notice.act, 'discovery-notice-act') : null}
      {notice.second ? press(notice.second, onSecond, 'discovery-notice-second') : null}
    </View>
  );
}

/** How far a row must be slid for it to act. */
const SLIDE = 80;

/** A row slid to the left to choose where it goes (E175); the same is offered to VoiceOver as an action. */
export function Slide({ label, onSlide, testID, children }: { label: string; onSlide: () => void; testID: string; children: ReactNode }) {
  const p = usePalette();
  const [x] = useState(() => new Animated.Value(0));
  const act = useRef(onSlide);
  act.current = onSlide;
  const responder = useMemo(() => {
    const back = () => Animated.spring(x, { toValue: 0, useNativeDriver: false, bounciness: 0 }).start();
    return PanResponder.create({
      onMoveShouldSetPanResponder: (_event, gesture) => gesture.dx < -12 && Math.abs(gesture.dx) > Math.abs(gesture.dy) * 2,
      onPanResponderTerminationRequest: () => false,
      onPanResponderMove: (_event, gesture) => x.setValue(Math.max(-SLIDE * 1.5, Math.min(0, gesture.dx))),
      onPanResponderRelease: (_event, gesture) => {
        back();
        if (gesture.dx <= -SLIDE) act.current();
      },
      onPanResponderTerminate: back,
    });
  }, [x]);
  return (
    <View testID={testID} accessibilityActions={[{ name: 'choose', label }]} onAccessibilityAction={() => act.current()}>
      <View importantForAccessibility="no-hide-descendants" accessibilityElementsHidden style={{ position: 'absolute', top: 0, bottom: 0, right: 0, width: SLIDE * 1.5, alignItems: 'flex-end', justifyContent: 'center', paddingRight: 8, backgroundColor: p.mossTint }}>
        <Text style={{ fontSize: 13, fontWeight: '600', color: p.mossInk }}>{label}</Text>
      </View>
      <Animated.View {...responder.panHandlers} style={{ backgroundColor: p.raised, transform: [{ translateX: x }] }}>
        {children}
      </Animated.View>
    </View>
  );
}

/** A choice among several, pressed or not: whom she looks at, or who finds out. */
export function Chips({ chips, on, onPick, label, testID, wrap }: { chips: readonly { id: string | null; name: string }[]; on: string | null; onPick: (id: string | null) => void; label: string; testID: string; wrap?: boolean }) {
  const p = usePalette();
  const all = chips.map((chip) => {
    const pressed = on === chip.id;
    return (
      <Pressable key={chip.id ?? 'all'} testID={`${testID}-${chip.id ?? 'all'}`} accessibilityRole="button" accessibilityState={{ selected: pressed }} accessibilityLabel={chip.name} onPress={() => onPick(chip.id)} style={{ minHeight: 44, justifyContent: 'center' }}>
        <View style={{ minHeight: 32, paddingHorizontal: 13, borderRadius: 16, justifyContent: 'center', backgroundColor: pressed ? p.mossTint : p.sunk }}>
          <Text style={{ fontSize: 14, fontWeight: pressed ? '600' : '400', color: pressed ? p.mossInk : p.ink2 }}>{chip.name}</Text>
        </View>
      </Pressable>
    );
  });
  if (wrap) return <View testID={testID} accessibilityLabel={label} style={{ flexDirection: 'row', flexWrap: 'wrap', columnGap: 8 }}>{all}</View>;
  return (
    <ScrollView testID={testID} accessibilityLabel={label} horizontal showsHorizontalScrollIndicator={false} style={{ flexGrow: 0 }} contentContainerStyle={{ gap: 8 }}>
      {all}
    </ScrollView>
  );
}
