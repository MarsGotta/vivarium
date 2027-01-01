// The one popup of the header image: where to take it from, what to do with it, or what it shows.
import { useEffect, useRef, useState } from 'react';
import { AccessibilityInfo, Pressable, Text, TextInput, View, useWindowDimensions } from 'react-native';
import { es } from '@ui/copy/es';

import { actionsFor, SOURCES, type ActionId } from './cover-model';
import { touched } from '../../copy/copy';
import type { CoverController, CoverPopup as Popup } from './use-cover';
import { prose } from '../../ui/kit';
import { usePalette, withAlpha } from '../../theme/palette';
import { useInsets } from '../../ui/insets';
import { AppModal } from '../../ui/modal';
import { ActionBar, MenuRows } from './cover';

/** How long she pauses before what she writes of the image is saved, as on the Mac. */
const PAUSE_MS = 500;
/** What the iPhone's keyboard takes of the foot of the window, which the card stays above. */
const KEYBOARD = 360;

const MENU = 262;
const CARD = 320;

type Place = { readonly top: number } & ({ readonly width: number; readonly left: number } | { readonly right: number });

/** Where the popup goes, beside what she touched and inside the window. */
function placeOf({ kind, spot }: Popup, wide: boolean, window: { width: number; height: number }, tall: number, top: number): Place {
  const card = kind === 'describe';
  const over = wide && kind !== 'sources' && spot.height > 0;
  const below = spot.y + spot.height + (spot.height > 0 ? 16 : 0);
  const wanted = over ? spot.y + (card ? 54 : 10) : below;
  const lowest = window.height - tall - (card && !wide ? KEYBOARD : 24);
  const at = Math.max(top, Math.min(wanted, lowest));
  // The iPad's bar is as wide as its words, so it is held by its right edge, inside the image's.
  if (over && kind === 'actions') return { top: at, right: Math.max(8, window.width - spot.x - spot.width + 10) };
  const width = card ? CARD : MENU;
  const left = over ? spot.x + spot.width - width - 10 : card ? (window.width - width) / 2 : spot.x;
  return { top: at, width, left: Math.max(8, Math.min(left, window.width - width - 8)) };
}

/** «Describe la imagen»: what is written is saved by itself, after a pause and when the card goes. */
function Describe({ words, onSave, onDone }: { words: string; onSave: (words: string) => void; onDone: () => void }) {
  const p = usePalette();
  const [text, setText] = useState(words);
  const written = useRef(words);
  // The one of the part the card was opened over, whatever part is under it by the time it writes.
  const [save] = useState(() => onSave);
  useEffect(() => {
    const timer = setTimeout(() => save(written.current), PAUSE_MS);
    return () => clearTimeout(timer);
  }, [text, save]);
  useEffect(() => () => save(written.current), [save]);
  return (
    <View style={{ padding: 14 }}>
      <Text style={{ fontSize: 15, fontWeight: '600', color: p.ink }}>{es.cover.describeTitle}</Text>
      <Text style={{ fontSize: 14, lineHeight: 20, color: p.ink2 }}>{es.cover.describeHelp}</Text>
      <TextInput
        testID="cover-words"
        accessibilityLabel={es.cover.describeLabel}
        multiline
        autoFocus
        value={text}
        onChangeText={(next) => {
          written.current = next.replace(/\s*\n\s*/g, ' ');
          setText(written.current);
        }}
        style={[prose(false), { minHeight: 60, marginTop: 8, marginBottom: 10, paddingVertical: 8, paddingHorizontal: 10, borderWidth: 1, borderColor: p.moss, borderRadius: 8, fontSize: 15, color: p.ink, backgroundColor: p.paper }]}
      />
      <Pressable testID="cover-described" accessibilityRole="button" accessibilityLabel={es.cover.done} onPress={onDone} style={{ alignSelf: 'flex-start', minHeight: 36, paddingHorizontal: 14, borderRadius: 18, justifyContent: 'center', backgroundColor: p.sunk }}>
        <Text style={{ fontSize: 15, fontWeight: '600', color: p.ink }}>{es.cover.done}</Text>
      </Pressable>
    </View>
  );
}

function Content({ cover, popup, wide, frozen }: { cover: CoverController; popup: Popup; wide: boolean; frozen: boolean }) {
  if (popup.kind === 'sources') return <MenuRows rows={SOURCES} onPick={(source) => cover.close(() => void cover.choose(source))} />;
  if (popup.kind === 'describe') return <Describe words={cover.held.cover?.alt ?? ''} onSave={cover.describe} onDone={() => cover.close()} />;
  const pick = (action: ActionId) => {
    if (action === 'change') cover.show('sources', popup.spot);
    else if (action === 'describe') cover.show('describe', popup.spot);
    else cover.close(() => void (action === 'keep' ? cover.keep() : cover.remove()));
  };
  return wide ? <ActionBar frozen={frozen} onPick={pick} /> : <MenuRows rows={actionsFor(frozen)} onPick={pick} />;
}

export function CoverPopup({ cover, wide, frozen }: { cover: CoverController; wide: boolean; frozen: boolean }) {
  const p = usePalette();
  const window = useWindowDimensions();
  const insets = useInsets();
  const [tall, setTall] = useState(0);
  const [still, setStill] = useState(false);
  useEffect(() => {
    void AccessibilityInfo.isReduceMotionEnabled?.()?.then(setStill);
  }, []);
  const { popup } = cover;
  if (!popup) return null;
  return (
    <AppModal visible={cover.open} transparent animationType={still ? 'none' : 'fade'} onRequestClose={() => cover.close()} onDismiss={cover.gone}>
      <Pressable testID="cover-scrim" accessibilityLabel={touched.close} onPress={() => cover.close()} style={{ flex: 1 }} />
      <View
        testID={`cover-popup-${popup.kind}`}
        accessibilityViewIsModal
        onLayout={(event) => setTall(event.nativeEvent.layout.height)}
        style={{ position: 'absolute', ...placeOf(popup, wide, window, tall, insets.top + 8), overflow: 'hidden', borderRadius: 12, backgroundColor: p.raised, borderWidth: 1, borderColor: p.line, boxShadow: `0 12px 32px -12px ${withAlpha(p.shadowRgb, 0.35)}` }}
      >
        <Content cover={cover} popup={popup} wide={wide} frozen={frozen} />
      </View>
    </AppModal>
  );
}
