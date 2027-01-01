// The strip over the place a result took her to (iPhoneBuscarAbierto, iPadBuscarAbierto): where she is among the results, the
// one before and the one after, and the way out. It stands only on that place.
import { useState } from 'react';
import { Pressable, Text, View } from 'react-native';
import type { SearchResult } from '@engine/bindings';

import { es, fill } from '@ui/copy/es';
import { useSearch, useTrip } from './search-context';
import { usePalette } from '../../theme/palette';
import { useWide } from '../../ui/board';
import { Icon } from '../../ui/Icon';
import '../../ui/icons';
import { useTravel } from './use-travel';

const words = es.search.strip;

/** The narrowest strip that says its buttons in words, on one line; under it (an iPad held upright) they are signs. */
const WORDS_FROM = 620;

function Press({ label, icon, shown, onPress, testID, disabled }: { label: string; icon: string; shown?: string; onPress: () => void; testID: string; disabled?: boolean }) {
  const p = usePalette();
  return (
    <Pressable
      testID={testID}
      accessibilityRole="button"
      accessibilityLabel={label}
      accessibilityState={{ disabled: disabled === true }}
      disabled={disabled}
      onPress={onPress}
      style={{ minHeight: 44, minWidth: 44, flexDirection: 'row', alignItems: 'center', justifyContent: 'center', gap: 4, paddingHorizontal: shown ? 8 : 0, opacity: disabled ? 0.35 : 1 }}
    >
      <Icon name={icon} size={shown ? 16 : 20} color={p.moss} />
      {shown ? <Text style={{ fontSize: 13, fontWeight: '600', color: p.moss }}>{shown}</Text> : null}
    </Pressable>
  );
}

/** `here` says whether the screen is the place of the result she opened. */
export function SearchStrip({ here }: { here: (result: SearchResult) => boolean }) {
  return useTrip(here) ? <Standing /> : null;
}

function Standing() {
  const p = usePalette();
  const wide = useWide();
  const [room, setRoom] = useState(WORDS_FROM);
  const said = wide && room >= WORDS_FROM;
  const { session } = useSearch();
  const { back, step, leave } = useTravel();
  const at = session?.positionOfTrip();
  if (!at) return null;
  const position = fill(words.position, { words: at.words, at: String(at.at), total: String(at.total) });
  return (
    <View
      testID="search-strip"
      onLayout={({ nativeEvent }) => setRoom(nativeEvent.layout.width)}
      accessibilityLabel={words.label}
      style={{ flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', minHeight: 48, paddingLeft: wide ? 12 : 16, paddingRight: wide ? 12 : 4, backgroundColor: p.window, borderBottomWidth: 1, borderBottomColor: p.line }}
    >
      {wide ? <Press label={words.back} shown={said ? words.back : words.backShort} icon="chevron-left" onPress={back} testID="strip-back" /> : null}
      <Text accessibilityLiveRegion="polite" style={{ flex: 1, minWidth: 120, fontSize: wide ? 13 : 15, textAlign: wide ? 'center' : 'left', color: p.ink2 }}>
        {position}
      </Text>
      <Press label={words.previous} shown={said ? words.previous : undefined} icon="chevron-up" disabled={at.at <= 1} onPress={() => void step(-1)} testID="strip-previous" />
      <Press label={words.next} shown={said ? words.next : undefined} icon="chevron-down" disabled={at.at >= at.total} onPress={() => void step(1)} testID="strip-next" />
      <Press label={words.leave} icon="x" onPress={leave} testID="strip-leave" />
    </View>
  );
}
