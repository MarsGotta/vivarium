// The menu of a marked word, as the desktop's `vv-spelling-menu` offers it: the checker's guesses (the first one in bold), then «Añadir al
// diccionario propio» and «Ignorar en este árbol». A finger has no pointer to put a menu beside, so it rises from the bottom of the
// screen above the keyboard, as iOS draws its own action menus; on the iPad it keeps the width of a menu (270 points, as on the Mac).
import { KeyboardAvoidingView, Platform, Pressable, ScrollView, Text, View, useWindowDimensions } from 'react-native';
import { es } from '@ui/copy/es';

import { review as words } from '../../copy/copy';
import { usePalette, withAlpha } from '../../theme/palette';
import type { SpellingMenuState } from './use-spelling';
import { AppModal } from '../../ui/modal';
import { useInsets } from '../../ui/insets';

/** `.vv-mi`: a row of the menu, 44 points tall for a finger (the Mac draws 26). */
function Row({ label, strong, onPress, testID }: { label: string; strong?: boolean; onPress: () => void; testID: string }) {
  const p = usePalette();
  return (
    <Pressable
      testID={testID}
      accessibilityRole="menuitem"
      accessibilityLabel={label}
      onPress={onPress}
      style={({ pressed }) => ({ minHeight: 44, paddingHorizontal: 12, borderRadius: 8, justifyContent: 'center', backgroundColor: strong || pressed ? p.mossTint : 'transparent' })}
    >
      <Text numberOfLines={1} style={{ fontSize: 17, fontWeight: strong ? '600' : '400', color: strong ? p.mossInk : p.ink }}>
        {label}
      </Text>
    </Pressable>
  );
}

export function SpellingMenu({
  menu,
  onUse,
  onKeep,
  onIgnore,
  onDismiss,
}: {
  menu: SpellingMenuState | null;
  onUse: (text: string) => void;
  onKeep: (word: string) => void;
  onIgnore: (word: string) => void;
  onDismiss: () => void;
}) {
  const p = usePalette();
  const insets = useInsets();
  const { width } = useWindowDimensions();
  if (!menu) return null;
  const word = menu.target.word;
  const menuWidth = width >= 700 ? 340 : Math.min(width - 32, 360);
  return (
    <AppModal visible transparent animationType="fade" onRequestClose={onDismiss}>
      <Pressable accessibilityLabel={words.close} onPress={onDismiss} testID="spelling-scrim" style={{ position: 'absolute', top: 0, left: 0, right: 0, bottom: 0, backgroundColor: withAlpha(p.scrimRgb, 0.2) }} />
      <KeyboardAvoidingView behavior={Platform.OS === 'ios' ? 'padding' : undefined} pointerEvents="box-none" style={{ flex: 1, justifyContent: 'flex-end', alignItems: 'center' }}>
        <View
          testID="spelling-menu"
          accessibilityRole="menu"
          accessibilityLabel={es.spelling.heading}
          // A margin: the keyboard's padding replaces any bottom padding of the avoiding view.
          style={{ width: menuWidth, maxHeight: 420, marginBottom: Math.max(insets.bottom, 12) + 8, padding: 5, borderRadius: 14, backgroundColor: p.raised, boxShadow: `0 10px 30px -8px ${withAlpha(p.shadowRgb, 0.35)}, 0 0 0 1px ${withAlpha(p.shadowRgb, 0.06)}` }}
        >
          <Text numberOfLines={1} style={{ fontSize: 13, fontWeight: '600', color: p.ink3, paddingHorizontal: 12, paddingTop: 8, paddingBottom: 4 }}>
            {`«${word}»`}
          </Text>
          <ScrollView keyboardShouldPersistTaps="handled" bounces={false}>
            {menu.suggestions.map((guess, index) => (
              <Row key={guess} label={guess} strong={index === 0} onPress={() => onUse(guess)} testID={`spelling-use-${guess}`} />
            ))}
            {menu.suggestions.length > 0 ? <View style={{ height: 1, backgroundColor: p.line, marginVertical: 4, marginHorizontal: 6 }} /> : null}
            <Row label={es.spelling.addMarked} onPress={() => onKeep(word)} testID="spelling-keep" />
            <Row label={es.spelling.ignoreInTree} onPress={() => onIgnore(word)} testID="spelling-ignore" />
          </ScrollView>
        </View>
      </KeyboardAvoidingView>
    </AppModal>
  );
}
