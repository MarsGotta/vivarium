// What a tree is at, told apart by its shape and never by colour (`.vv-es` of the boards).
import { Text, View } from 'react-native';

import { es } from '@ui/copy/es';
import type { TreeState } from '@engine/bindings';

import { usePalette } from '../theme/palette';

export function StateGlyph({ state }: { state: TreeState }) {
  const p = usePalette();
  if (state === 'paused') {
    return (
      <View style={{ width: 12, height: 12, flexDirection: 'row', justifyContent: 'center', gap: 3 }}>
        <View style={{ width: 2.5, height: 12, backgroundColor: p.ink3 }} />
        <View style={{ width: 2.5, height: 12, backgroundColor: p.ink3 }} />
      </View>
    );
  }
  return (
    <View style={{ width: 12, height: 12, borderRadius: 6, borderWidth: 1.5, borderColor: p.ink3, borderStyle: state === 'idea' ? 'dashed' : 'solid', overflow: 'hidden', alignItems: 'center', justifyContent: 'center', backgroundColor: state === 'finished' ? p.ink3 : 'transparent' }}>
      {state === 'writing' ? <View style={{ position: 'absolute', left: 0, top: 0, bottom: 0, width: 4.5, backgroundColor: p.ink3 }} /> : null}
      {state === 'reviewing' ? <View style={{ width: 5, height: 5, borderRadius: 3, backgroundColor: p.ink3 }} /> : null}
    </View>
  );
}

/** The glyph and its name, in one line. */
export function StateName({ state, size = 14, color }: { state: TreeState; size?: number; color?: string }) {
  const p = usePalette();
  return (
    <View style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
      <StateGlyph state={state} />
      <Text style={{ fontSize: size, lineHeight: size + 5, color: color ?? p.ink3 }}>{es.library.states[state].name}</Text>
    </View>
  );
}
