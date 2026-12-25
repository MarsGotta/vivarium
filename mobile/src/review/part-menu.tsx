// «⋯» of the writing screen: what is done with the part beyond writing it. Marking it published asks first; a published one has its
// cycle to close.
import { Pressable, Text, View } from 'react-native';
import { es } from '@ui/copy/es';

import { review as words } from '../model/copy';
import { usePalette, withAlpha } from '../theme/palette';
import { useInsets } from '../ui/insets';
import { AppModal } from '../ui/modal';

export function PartMenu({ visible, published, onClose, onPick, onApprove, onAddImage }: {
  visible: boolean;
  published: boolean;
  onClose: () => void;
  onPick: () => void;
  /** «Aprobar», for a part that is a draft. */
  onApprove?: (() => void) | undefined;
  /** «Añadir imagen de cabecera», for a part with none that may take one. */
  onAddImage?: (() => void) | undefined;
}) {
  const p = usePalette();
  const insets = useInsets();
  if (!visible) return null;
  const label = published ? words.publish.closeCycle : es.norm.mark;
  return (
    <AppModal visible transparent animationType="fade" onRequestClose={onClose}>
      <Pressable accessibilityLabel={words.close} onPress={onClose} style={{ flex: 1 }}>
        <View
          style={{ position: 'absolute', top: insets.top + 46, right: 12, minWidth: 230, borderRadius: 12, backgroundColor: p.raised, boxShadow: `0 8px 30px -8px ${withAlpha(p.shadowRgb, 0.35)}` }}
        >
          {onApprove ? (
            <Pressable testID="part-menu-approve" accessibilityRole="menuitem" accessibilityLabel={es.secondReading.approve} onPress={onApprove} style={{ minHeight: 44, paddingHorizontal: 16, justifyContent: 'center', borderBottomWidth: 1, borderBottomColor: p.line }}>
              <Text style={{ fontSize: 17, color: p.ink }}>{es.secondReading.approve}</Text>
            </Pressable>
          ) : null}
          {onAddImage ? (
            <Pressable testID="part-menu-image" accessibilityRole="menuitem" accessibilityLabel={es.cover.add} onPress={onAddImage} style={{ minHeight: 44, paddingHorizontal: 16, justifyContent: 'center', borderBottomWidth: 1, borderBottomColor: p.line }}>
              <Text style={{ fontSize: 17, color: p.ink }}>{es.cover.add}</Text>
            </Pressable>
          ) : null}
          <Pressable testID="part-menu-publish" accessibilityRole="menuitem" accessibilityLabel={label} onPress={onPick} style={{ minHeight: 44, paddingHorizontal: 16, justifyContent: 'center' }}>
            <Text style={{ fontSize: 17, color: p.ink }}>{label}</Text>
          </Pressable>
        </View>
      </Pressable>
    </AppModal>
  );
}
