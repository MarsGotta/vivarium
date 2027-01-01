// «Empezar con otro espacio», from Ajustes › Conexiones: this device holds the copy of one space, and to take another the one it has
// leaves first. The sheet says what is only here before she decides, and asks once more: what it takes off does not come back.
import { router } from 'expo-router';
import { useState } from 'react';
import { ScrollView, Text, View } from 'react-native';

import { useHub } from '../phone/hub-context';
import { useSpace } from '../../space/space-context';
import { useStartOver, type Ended } from './use-start-over';
import { startOver as words } from '../../copy/copy';
import { lostLines } from './start-over';
import { fill } from '../phone/sync';
import { usePalette, withAlpha } from '../../theme/palette';
import { Btn } from '../../ui/kit';
import { AppModal } from '../../ui/modal';
import { Lines } from '../../ui/skeletons';
import { Skeleton } from '../../ui/waits';
import { useInsets } from '../../ui/insets';
import { useNames } from '../phone/ConflictSheet';

/** What the Mac will send afterwards, when that is not simply the space it has open. */
function useAfterwards(): string | null {
  const { state, facts } = useHub();
  const { space } = useSpace();
  if (state.kind !== 'connected') return state.kind === 'otherSpace' ? null : words.away;
  const held = space?.linkedSpace();
  return held && facts?.space === held ? words.same : null;
}

function Lost({ lines }: { lines: readonly string[] }) {
  const p = usePalette();
  if (lines.length === 0) {
    return (
      <Text testID="start-over-safe" style={{ marginTop: 14, fontSize: 15, lineHeight: 21, color: p.ink2 }}>
        {words.safe}
      </Text>
    );
  }
  return (
    <View testID="start-over-lost" style={{ marginTop: 14, padding: 14, borderRadius: 12, backgroundColor: p.sunk }}>
      <Text style={{ fontSize: 15, lineHeight: 21, fontWeight: '600', color: p.ink }}>{words.lost}</Text>
      {lines.map((line) => (
        <Text key={line} style={{ marginTop: 4, fontSize: 15, lineHeight: 21, color: p.ink2 }}>
          {line}
        </Text>
      ))}
      <Text style={{ marginTop: 8, fontSize: 13, lineHeight: 18, color: p.ink3 }}>{words.keep}</Text>
    </View>
  );
}

export function StartOverSheet({ visible, onClose, device }: { visible: boolean; onClose: () => void; device: 'iPhone' | 'iPad' }) {
  const p = usePalette();
  const insets = useInsets();
  const names = useNames();
  const { leaving, unread, start } = useStartOver(visible);
  const afterwards = useAfterwards();
  // She says yes to what the sheet shows: when that changes, it asks again.
  const [sure, setSure] = useState<string | null>(null);
  const [ended, setEnded] = useState<Ended | null>(null);
  const asking = leaving !== null && sure === leaving.stamp;
  const lines = leaving ? lostLines(leaving, names, leaving.unwritten) : [];

  const close = () => {
    setSure(null);
    setEnded(null);
    onClose();
  };
  const go = () => {
    const how = start();
    setSure(null);
    setEnded(how);
    if (how === 'done') router.replace('/biblioteca');
  };

  return (
    <AppModal visible={visible} transparent animationType="slide" onRequestClose={close}>
      <View style={{ flex: 1, justifyContent: 'flex-end', backgroundColor: withAlpha(p.shadowRgb, 0.28) }}>
        <View
          testID="start-over-sheet"
          style={{ maxHeight: '85%', backgroundColor: p.window, borderTopLeftRadius: 14, borderTopRightRadius: 14, paddingBottom: Math.max(insets.bottom, 16), paddingHorizontal: 20 }}
        >
          <View style={{ alignSelf: 'center', width: 36, height: 5, marginTop: 6, borderRadius: 3, backgroundColor: p.line2 }} />
          <Text accessibilityRole="header" style={{ marginTop: 18, fontSize: 17, fontWeight: '600', textAlign: 'center', color: p.ink }}>
            {asking ? fill(words.sure, { device }) : words.title}
          </Text>
          <ScrollView style={{ flexGrow: 0 }}>
            {asking ? null : <Text style={{ marginTop: 10, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{fill(words.lead, { device })}</Text>}
            {leaving ? <Lost lines={lines} /> : unread ? <Text style={{ marginTop: 14, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{words.unread}</Text> : null}
            {/* Read once no sync runs: until then what would be lost is still changing. */}
            {!leaving && !unread ? (
              <Skeleton style={{ marginTop: 14 }}>
                <Lines widths={['92%', '64%']} />
              </Skeleton>
            ) : null}
            {afterwards && !asking ? (
              <Text testID="start-over-after" style={{ marginTop: 14, fontSize: 15, lineHeight: 21, color: p.ink2 }}>
                {afterwards}
              </Text>
            ) : null}
            {asking ? <Text style={{ marginTop: 14, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{words.noWayBack}</Text> : null}
            {ended && ended !== 'done' ? (
              <Text testID="start-over-ended" accessibilityLiveRegion="polite" style={{ marginTop: 14, fontSize: 15, lineHeight: 21, color: p.ink }}>
                {words.ended[ended]}
              </Text>
            ) : null}
          </ScrollView>
          {asking ? (
            <Btn wide label={lines.length > 0 ? words.loseIt : words.go} onPress={go} style={{ marginTop: 20 }} testID="start-over-go" />
          ) : leaving ? (
            <Btn
              wide
              variant="secondary"
              label={words.next}
              onPress={() => {
                setEnded(null);
                setSure(leaving.stamp);
              }}
              style={{ marginTop: 20 }}
              testID="start-over-next"
            />
          ) : null}
          <Btn wide variant="quiet" label={words.cancel} onPress={close} style={{ marginTop: 8 }} testID="start-over-close" />
        </View>
      </View>
    </AppModal>
  );
}
