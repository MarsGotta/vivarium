// A list she orders by hand: a long press on a row shows the handles (or they stand there always), and a handle drags its row. The
// handle also moves one step up or down as an accessibility action.
import { useMemo, useRef, useState, type ReactNode } from 'react';
import { PanResponder, View } from 'react-native';

import { usePalette } from '../theme/palette';
import { Icon } from './Icon';

interface Props<T> {
  readonly items: readonly T[];
  readonly keyOf: (item: T) => string;
  /** `to` is the place the item goes to in the list. */
  readonly move: (from: number, to: number) => void;
  readonly draw: (item: T, index: number, sort: () => void) => ReactNode;
  readonly handle: string;
  /** Rows she writes in cannot take a long press: their handles stand there always. */
  readonly always?: boolean;
}

export function Sortable<T>({ items, keyOf, move, draw, handle, always }: Props<T>) {
  const [sorting, setSorting] = useState(false);
  const heights = useRef(new Map<string, number>());
  return (
    <View>
      {items.map((item, index) => (
        <View key={keyOf(item)} onLayout={(event) => heights.current.set(keyOf(item), event.nativeEvent.layout.height)} style={{ flexDirection: 'row', alignItems: 'center' }}>
          <View style={{ flex: 1, minWidth: 0 }}>{draw(item, index, () => setSorting((was) => !was))}</View>
          {sorting || always ? (
            <Handle
              label={handle}
              testID={`handle-${index}`}
              drag={(dy) => move(index, Math.max(0, Math.min(items.length - 1, index + Math.round(dy / (heights.current.get(keyOf(item)) || 52)))))}
              step={(by) => move(index, Math.max(0, Math.min(items.length - 1, index + by)))}
            />
          ) : null}
        </View>
      ))}
    </View>
  );
}

export function Handle({ label, drag, step, testID }: { label: string; drag: (dy: number) => void; step: (by: number) => void; testID: string }) {
  const p = usePalette();
  const dropped = useRef(drag);
  dropped.current = drag;
  const responder = useMemo(
    () =>
      PanResponder.create({
        onStartShouldSetPanResponder: () => true,
        onPanResponderTerminationRequest: () => false,
        onPanResponderRelease: (_, gesture) => dropped.current(gesture.dy),
      }),
    [],
  );
  return (
    <View {...responder.panHandlers}>
      <View
        accessible
        testID={testID}
        accessibilityRole="adjustable"
        accessibilityLabel={label}
        accessibilityActions={[{ name: 'decrement' }, { name: 'increment' }]}
        onAccessibilityAction={(event) => step(event.nativeEvent.actionName === 'increment' ? 1 : -1)}
        style={{ width: 44, height: 44, alignItems: 'center', justifyContent: 'center' }}
      >
        <Icon name="grip-vertical" size={18} color={p.ink3} />
      </View>
    </View>
  );
}

/** The list with the item at `from` moved to `to`. */
export function moved<T>(items: readonly T[], from: number, to: number): T[] {
  const next = [...items];
  const [one] = next.splice(from, 1);
  if (one !== undefined) next.splice(to, 0, one);
  return next;
}
