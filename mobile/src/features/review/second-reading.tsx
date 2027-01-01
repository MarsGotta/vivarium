// Approving a part on the phone and the iPad (iPhoneSegundaLectura, iPhoneSegundaLecturaFin): the sheet, or the column, that says
// who reads, each of its readings, what it left and what can be done; and the line under the part's name once she closes it.
import { useEffect, useRef, useState } from 'react';
import { AccessibilityInfo, Animated, Pressable, Text, View } from 'react-native';
import Svg, { Rect } from 'react-native-svg';
import { es } from '@ui/copy/es';
import type { OutsidePassage } from '@engine/bindings';

import { review as words } from '../../copy/copy';
import type { FoundRow, SheetCard } from './second-reading-model';
import { PROSE_FONT } from '../../theme/vivarium-theme';
import { usePalette } from '../../theme/palette';
import { Btn, IconButton } from '../../ui/kit';
import { AnswerWait } from '../../ui/waits';
import { PhoneSheet, SidePanel } from '../../ui/frame';
import type { SecondReadingController } from './use-second-reading';

const copy = es.secondReading;

/** Vivarium's symbol, breathing while it reads; still with «Reducir movimiento». */
function Symbol() {
  const p = usePalette();
  const breath = useRef(new Animated.Value(1)).current;
  useEffect(() => {
    let loop: Animated.CompositeAnimation | null = null;
    let live = true;
    void AccessibilityInfo.isReduceMotionEnabled().then((reduced) => {
      if (reduced || !live) return;
      const to = (value: number) => Animated.timing(breath, { toValue: value, duration: 900, useNativeDriver: true });
      loop = Animated.loop(Animated.sequence([to(0.45), to(1)]));
      loop.start();
    });
    return () => {
      live = false;
      loop?.stop();
    };
  }, [breath]);
  return (
    <Animated.View style={{ opacity: breath }} accessibilityElementsHidden importantForAccessibility="no-hide-descendants">
      <Svg width={28} height={28} viewBox="0 0 100 100">
        <Rect x="30" y="5" width="44" height="14" rx="7" fill={p.moss} />
        <Rect x="6" y="26" width="84" height="14" rx="7" fill={p.moss} />
        <Rect x="24" y="47" width="64" height="14" rx="7" fill={p.moss} />
        <Rect x="43" y="47" width="14" height="48" rx="7" fill={p.moss} />
      </Svg>
    </Animated.View>
  );
}

/** What changed, paragraph by paragraph: what went is struck and what came is washed. */
export function Passages({ passages, none }: { passages: readonly OutsidePassage[] | 'none'; none: string }) {
  const p = usePalette();
  const plain = { fontSize: 15, lineHeight: 21, color: p.ink2 } as const;
  if (passages === 'none' || passages.length === 0) return <Text style={plain}>{none}</Text>;
  return (
    <View style={{ gap: 8 }}>
      {passages.map((passage, index) => (
        <Text key={index} style={{ fontFamily: PROSE_FONT, fontSize: 16, lineHeight: 24, color: p.ink }}>
          {passage.label ? <Text style={{ color: p.ink3 }}>{`${passage.label}: `}</Text> : null}
          {passage.pieces.map((piece, at) => (
            <Text
              key={at}
              accessibilityLabel={piece.text}
              style={piece.kind === 'removed' ? { color: p.ink3, textDecorationLine: 'line-through' } : piece.kind === 'added' ? { backgroundColor: p.mossTint } : undefined}
            >
              {piece.text}
            </Text>
          ))}
        </Text>
      ))}
    </View>
  );
}

function Lenses({ card }: { card: SheetCard }) {
  const p = usePalette();
  return (
    <View>
      {card.lenses.map((lens) => (
        <View key={lens.label} accessible style={{ flexDirection: 'row', flexWrap: 'wrap', justifyContent: 'space-between', gap: 8, paddingVertical: 11, borderTopWidth: 1, borderTopColor: p.line }}>
          <Text style={{ fontSize: 16, color: p.ink }}>{lens.label}</Text>
          <Text style={{ fontSize: 16, color: p.ink3 }}>{lens.state}</Text>
        </View>
      ))}
    </View>
  );
}

/** The card itself, the same in the iPhone's sheet and in the iPad's column. */
export function ReadingBody({ ctl, found }: { ctl: SecondReadingController; found: readonly FoundRow[] }) {
  const p = usePalette();
  const { card } = ctl;
  if (ctl.asking) {
    return (
      <View testID="reading-asking" style={{ gap: 14 }}>
        <AnswerWait who={es.waits.mac} title={es.waits.askingMac} />
        <Btn testID="reading-approve" label={copy.approveWithout} variant="quiet" wide onPress={() => void ctl.approve()} />
      </View>
    );
  }
  if (!card) return null;
  const reading = card.kind === 'reading';
  const listed = card.kind === 'read' && found.length > 0;
  return (
    <View testID={`reading-${card.kind}`}>
      <View accessible accessibilityRole="header" accessibilityLiveRegion="polite" style={{ flexDirection: 'row', alignItems: 'center', gap: 12 }}>
        {reading ? <Symbol /> : null}
        <Text style={{ flex: 1, fontSize: 19, lineHeight: 26, fontWeight: '600', color: p.ink }}>{card.title}</Text>
      </View>
      {card.body ? <Text style={{ marginTop: 10, marginBottom: 12, fontFamily: PROSE_FONT, fontSize: 18, lineHeight: 27, color: p.ink2 }}>{card.body}</Text> : <View style={{ height: 12 }} />}
      {reading ? <Lenses card={card} /> : null}
      {listed
        ? found.map((row) => (
            <View key={row.id} accessible style={{ paddingVertical: 12, borderTopWidth: 1, borderTopColor: p.line }}>
              <Text style={{ fontSize: 14, color: p.ink3 }}>{row.where}</Text>
              <Text style={{ fontSize: 16, lineHeight: 22, color: p.ink }}>{row.text}</Text>
            </View>
          ))
        : null}
      {card.kind === 'reopened' && ctl.changes !== null ? <View style={{ marginBottom: 6 }}><Passages passages={ctl.changes} none={copy.noVersion} /></View> : null}
      <View style={{ gap: 8, marginTop: 14 }}>
        {reading ? (
          <>
            <Btn testID="reading-go-on" label={copy.keepWriting} variant="secondary" wide onPress={() => void ctl.act('goOnWriting')} />
            {card.actions.some((action) => action.act === 'approve') ? <Btn testID="reading-approve" label={copy.approveWithout} variant="quiet" wide onPress={() => void ctl.act('approve')} /> : null}
            <Btn testID="reading-stop" label={copy.stop} variant="quiet" small wide onPress={() => void ctl.act('stop')} />
          </>
        ) : (
          card.actions.map((action, index) => (
            <Btn key={action.act} testID={`reading-${action.act}`} label={action.label} variant={(card.kind === 'reopened' ? action.act === 'approve' : index === 0) ? 'secondary' : 'quiet'} wide onPress={() => void ctl.act(action.act)} />
          ))
        )}
      </View>
    </View>
  );
}

export function ReadingSheet({ ctl, found, wide }: { ctl: SecondReadingController; found: readonly FoundRow[]; wide: boolean }) {
  const p = usePalette();
  if (!ctl.open) return null;
  if (wide) {
    return (
      <SidePanel
        testID="panel-reading"
        fromTop
        header={
          <>
            <Text accessibilityRole="header" style={{ flex: 1, fontSize: 15, fontWeight: '600', color: p.ink }}>{copy.region}</Text>
            <IconButton name="x" label={words.close} onPress={ctl.close} testID="sheet-close" />
          </>
        }
      >
        <ReadingBody ctl={ctl} found={found} />
      </SidePanel>
    );
  }
  return (
    <PhoneSheet visible bare onClose={ctl.close} title={copy.region} testID="panel-reading">
      <ReadingBody ctl={ctl} found={found} />
    </PhoneSheet>
  );
}

/** Under the part's name once the sheet is closed: what the card would say, and it opens it again. */
export function ReadingLine({ ctl }: { ctl: SecondReadingController }) {
  const p = usePalette();
  const [pressed, setPressed] = useState(false);
  if (!ctl.line) return null;
  return (
    <Pressable
      testID="reading-line"
      accessibilityRole="button"
      accessibilityLabel={ctl.line}
      onPress={ctl.show}
      onPressIn={() => setPressed(true)}
      onPressOut={() => setPressed(false)}
      style={{ minHeight: 44, marginBottom: 10, paddingHorizontal: 12, borderRadius: 10, justifyContent: 'center', backgroundColor: pressed ? p.sunk : p.mossWash }}
    >
      <Text style={{ fontSize: 14, color: p.ink2 }}>{ctl.line}</Text>
    </Pressable>
  );
}
