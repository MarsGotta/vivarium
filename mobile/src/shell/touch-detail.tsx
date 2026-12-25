// There is no passing over a drawing with a finger: a touch explains what was touched, in the sheet of the iPhone or the panel of the
// iPad, and the drawing stays as it was. A touch never takes her to another screen: only «Abrir» does.
import { type ReactNode } from 'react';
import { Pressable, Text, View, useWindowDimensions } from 'react-native';

import { touched as words } from '../model/copy';
import { shellFor } from '../model/layout';
import { SidePanel } from '../review/frame';
import { usePalette, withAlpha } from '../theme/palette';
import { useInsets } from '../ui/insets';
import { Btn, IconButton } from '../ui/kit';
import { usePanelPlacement } from './side';

/** `.vm-sheet` low over a drawing (`iPhoneMapa`): it rises from the bottom, with no scrim, so the drawing can still be touched. */
export function LowSheet({ onClose, testID, children }: { onClose?: () => void; testID: string; children: ReactNode }) {
  const p = usePalette();
  const insets = useInsets();
  return (
    <View
      testID={testID}
      style={{
        position: 'absolute',
        left: 0,
        right: 0,
        bottom: 0,
        backgroundColor: p.raised,
        borderTopLeftRadius: 14,
        borderTopRightRadius: 14,
        boxShadow: `0 -4px 20px -6px ${withAlpha(p.shadowRgb, 0.25)}`,
      }}
    >
      <Pressable
        testID={onClose ? `${testID}-close` : undefined}
        accessible={onClose !== undefined}
        accessibilityRole="button"
        accessibilityLabel={words.close}
        disabled={!onClose}
        onPress={onClose}
        hitSlop={{ top: 10, bottom: 14 }}
        style={{ alignSelf: 'center', paddingHorizontal: 40, paddingTop: 6 }}
      >
        <View style={{ width: 36, height: 5, borderRadius: 3, backgroundColor: p.line2 }} />
      </Pressable>
      <View style={{ paddingTop: 12, paddingHorizontal: 16, paddingBottom: Math.max(insets.bottom, 34) }}>{children}</View>
    </View>
  );
}

/** What was touched: its name, what it is about and the one datum of the drawing said in words. */
export interface Touched {
  readonly title: string;
  readonly summary?: string;
  /** «Sale en 6 de 10 partes»: what the drawing says there, for who does not read drawings. */
  readonly datum?: string;
  /** Its face, where it has one. */
  readonly leading?: ReactNode;
  /** Where «Abrir» goes; left out where there is nothing to open. */
  readonly onOpen?: () => void;
  /** «Abrir», unless the drawing says what it opens. */
  readonly openLabel?: string;
}

function Body({ touched }: { touched: Touched }) {
  const p = usePalette();
  return (
    <View accessibilityLiveRegion="polite">
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: 10 }}>
        {touched.leading}
        <View style={{ flex: 1 }}>
          <Text accessibilityRole="header" style={{ fontSize: 17, lineHeight: 22, fontWeight: '600', color: p.ink }}>{touched.title}</Text>
          {touched.datum ? <Text testID="touched-datum" style={{ fontSize: 14, lineHeight: 20, color: p.ink3 }}>{touched.datum}</Text> : null}
        </View>
      </View>
      {touched.summary ? <Text testID="touched-summary" style={{ marginTop: 8, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{touched.summary}</Text> : null}
      {touched.onOpen ? (
        <View style={{ flexDirection: 'row', marginTop: 12 }}>
          <Btn small label={touched.openLabel ?? words.open} onPress={touched.onOpen} testID="touched-open" />
        </View>
      ) : null}
    </View>
  );
}

/**
 * The detail of what was touched in a visual view, or nothing. It goes last in the row that holds the view: on the iPad it is a column
 * at its right, or a sheet over the view where the window has no room for the column; on the iPhone always the sheet.
 */
export function TouchDetail({ touched, onClose }: { touched: Touched | null; onClose: () => void }) {
  const p = usePalette();
  const { width } = useWindowDimensions();
  const beside = usePanelPlacement() === 'beside' && shellFor(width) === 'sidebar';
  if (!touched) return null;
  if (!beside) {
    return (
      <LowSheet onClose={onClose} testID="touched-sheet">
        <Body touched={touched} />
      </LowSheet>
    );
  }
  const header = (
    <>
      <Text style={{ paddingLeft: 4, fontSize: 17, fontWeight: '600', color: p.ink }}>{words.title}</Text>
      <View style={{ flex: 1 }} />
      <IconButton name="x" label={words.close} color={p.ink2} onPress={onClose} testID="touched-panel-close" />
    </>
  );
  return (
    <SidePanel header={header} testID="touched-panel" fromTop>
      <Body touched={touched} />
    </SidePanel>
  );
}
