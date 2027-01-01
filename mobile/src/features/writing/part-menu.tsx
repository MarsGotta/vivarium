// «⋯» of the writing screen: what is done with the part beyond writing it. Marking it published asks first; a published one has its
// cycle to close.
import { Pressable, Text, View } from 'react-native';
import { agree, es } from '@ui/copy/es';
import type { Gender } from '@engine/bindings';

import { review as words } from '../../copy/copy';
import { usePalette, withAlpha } from '../../theme/palette';
import { useInsets } from '../../ui/insets';
import { AppModal } from '../../ui/modal';

export interface MenuItem {
  readonly id: string;
  readonly label: string;
  readonly onPress: () => void;
}

export function PartMenu({ visible, published, gender = 'feminine', inBar = false, onClose, onPick, onApprove, onVersions, onAddImage, approveLabel = es.secondReading.approve, together = false, more = [] }: {
  visible: boolean;
  published: boolean;
  /** The gender of the noun of the part's level. */
  gender?: Gender;
  /** «Marcar como publicada» stands in the bar: the menu leaves it out, unless it would be left empty. */
  inBar?: boolean;
  onClose: () => void;
  onPick: () => void;
  /** «Aprobar», for a part that is a draft. */
  onApprove?: (() => void) | undefined;
  /** «Ver versiones», for a text that keeps them. */
  onVersions?: (() => void) | undefined;
  /** «Añadir imagen de cabecera», for a part with none that may take one. */
  onAddImage?: (() => void) | undefined;
  /** «Aprobar el tema», where the work comes out together. */
  approveLabel?: string;
  /** A work that comes out together is published whole: no text is marked by itself. */
  together?: boolean;
  /** What is done with the text and with its tree (MovilLibre «El menú ··· de un tema»). */
  more?: readonly MenuItem[];
}) {
  const p = usePalette();
  const insets = useInsets();
  if (!visible) return null;
  const label = published ? words.publish.closeCycle : agree(es.norm.mark, gender);
  const picks = published || (!together && (!inBar || (!onApprove && !onAddImage)));
  return (
    <AppModal visible transparent animationType="fade" onRequestClose={onClose}>
      <Pressable accessibilityLabel={words.close} onPress={onClose} style={{ flex: 1 }}>
        <View
          style={{ position: 'absolute', top: insets.top + 46, right: 12, minWidth: 230, borderRadius: 12, backgroundColor: p.raised, boxShadow: `0 8px 30px -8px ${withAlpha(p.shadowRgb, 0.35)}` }}
        >
          {onApprove ? (
            <Pressable testID="part-menu-approve" accessibilityRole="menuitem" accessibilityLabel={approveLabel} onPress={onApprove} style={{ minHeight: 44, paddingHorizontal: 16, justifyContent: 'center', borderBottomWidth: 1, borderBottomColor: p.line }}>
              <Text style={{ fontSize: 17, color: p.ink }}>{approveLabel}</Text>
            </Pressable>
          ) : null}
          {onVersions ? (
            <Pressable testID="part-menu-versions" accessibilityRole="menuitem" accessibilityLabel={es.cloud.change_.versions} onPress={onVersions} style={{ minHeight: 44, paddingHorizontal: 16, justifyContent: 'center', borderBottomWidth: 1, borderBottomColor: p.line }}>
              <Text style={{ fontSize: 17, color: p.ink }}>{es.cloud.change_.versions}</Text>
            </Pressable>
          ) : null}
          {onAddImage ? (
            <Pressable testID="part-menu-image" accessibilityRole="menuitem" accessibilityLabel={es.cover.add} onPress={onAddImage} style={{ minHeight: 44, paddingHorizontal: 16, justifyContent: 'center', borderBottomWidth: 1, borderBottomColor: p.line }}>
              <Text style={{ fontSize: 17, color: p.ink }}>{es.cover.add}</Text>
            </Pressable>
          ) : null}
          {picks ? (
            <Pressable testID="part-menu-publish" accessibilityRole="menuitem" accessibilityLabel={label} onPress={onPick} style={{ minHeight: 44, paddingHorizontal: 16, justifyContent: 'center' }}>
              <Text style={{ fontSize: 17, color: p.ink }}>{label}</Text>
            </Pressable>
          ) : null}
          {more.map((item) => (
            <Pressable key={item.id} testID={`part-menu-${item.id}`} accessibilityRole="menuitem" accessibilityLabel={item.label} onPress={item.onPress} style={{ minHeight: 44, paddingHorizontal: 16, justifyContent: 'center', borderTopWidth: 1, borderTopColor: p.line }}>
              <Text style={{ fontSize: 17, color: p.ink }}>{item.label}</Text>
            </Pressable>
          ))}
        </View>
      </Pressable>
    </AppModal>
  );
}
