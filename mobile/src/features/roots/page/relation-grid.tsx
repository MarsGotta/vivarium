// «Cómo la vive cada una», as a relation draws it: its texts per root in one column for each of the two it joins.
import { es } from '@ui/copy/es';
import { kindOf } from '@ui/rules/roots/properties';
import { boxesOf } from '@ui/rules/roots/root-page';
import { Pressable, Text, View } from 'react-native';

import { usePalette } from '../../../theme/palette';
import { Group, Sec } from '../../../ui/kit';
import type { Shown } from './shown';
import type { RootRow } from '@ui/rules/roots/root-page';
import type { OpenRoot } from './use-root';

export const isPerRoot = (row: RootRow): boolean => kindOf(row.property.holds) === 'text-per-root';

export function RelationGrid({ open, names, show }: { open: OpenRoot; names: readonly string[]; show: (next: Shown) => void }) {
  const rows = open.rows.filter(isPerRoot);
  if (!rows.length) return null;
  return (
    <>
      <Sec>{es.rootPage.twoWays.heading}</Sec>
      <Group testID="relation-grid">
        <Line cells={names.map((name) => ({ key: name, words: name }))} head />
        {rows.map((row) => (
          <GridRow key={row.property.name} open={open} row={row} names={names} press={() => show({ kind: 'property', name: row.property.name })} />
        ))}
      </Group>
    </>
  );
}

function GridRow({ open, row, names, press }: { open: OpenRoot; row: RootRow; names: readonly string[]; press: () => void }) {
  const p = usePalette();
  const boxes = boxesOf({ root: open.root, nodes: open.nodes, roots: open.roots }, row.property, open.state.data.properties);
  const cells = names.map((name) => ({ key: name, words: boxes.find((box) => box.name === name)?.words ?? '' }));
  return (
    <Pressable
      testID={`property-${row.property.name}`}
      accessibilityRole="button"
      accessibilityLabel={[row.property.name, ...cells.filter((cell) => cell.words).map((cell) => `${cell.key}: ${cell.words}`)].join(', ')}
      onPress={press}
      style={{ minHeight: 44, paddingTop: 9 }}
    >
      <View style={{ position: 'absolute', top: 0, left: 0, right: 0, height: 1, backgroundColor: p.line }} />
      <Text style={{ paddingHorizontal: 16, fontSize: 14, color: p.ink3 }}>{row.property.name}</Text>
      <Line cells={cells} />
    </Pressable>
  );
}

function Line({ cells, head }: { cells: readonly { key: string; words: string }[]; head?: boolean }) {
  const p = usePalette();
  return (
    <View style={{ flexDirection: 'row', gap: 12, paddingHorizontal: 16, paddingTop: head ? 10 : 2, paddingBottom: 10 }}>
      {cells.map((cell) => (
        <Text key={cell.key} style={{ flex: 1, fontSize: 16, lineHeight: 22, fontWeight: head ? '600' : '400', color: cell.words ? p.ink : p.ink3 }}>
          {cell.words || es.rootPage.properties.empty}
        </Text>
      ))}
    </View>
  );
}
