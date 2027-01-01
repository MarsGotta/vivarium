// What «Traer mi espacio» draws while the copy comes: how far it has got, and the trees as they arrive.
import type { CloudProgress } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';
import type { ArrivingLine } from '@ui/rules/cloud/cloud';
import { Text, View } from 'react-native';

import { phoneCloud } from '../../copy/cloud-copy';
import { usePalette } from '../../theme/palette';
import { ByFirstLine } from '../../ui/first-line';
import { Icon } from '../../ui/Icon';
import { Group } from '../../ui/kit';
import { Bar } from '../cloud/cloud-parts';

/** The bar and its count; on the iPad under the name of the copy, with the count beside it. */
export function Arriving({ progress, name, wide }: { progress: CloudProgress; name: string; wide: boolean }) {
  const p = usePalette();
  if (progress.total <= 0) return null;
  const count = fill(es.cloud.bring.files, { done: String(progress.done), total: String(progress.total) });
  return (
    <View>
      {wide ? (
        <View style={{ flexDirection: 'row', flexWrap: 'wrap', justifyContent: 'space-between', gap: 8, marginTop: 8 }}>
          <Text style={{ fontSize: 15, fontWeight: '600', color: p.ink }}>{fill(phoneCloud.bringingName, { name })}</Text>
          <Text testID="bring-counted" style={{ fontSize: 13, color: p.ink3 }}>{count}</Text>
        </View>
      ) : null}
      <Bar done={progress.done} total={progress.total} />
      {wide ? null : <Text testID="bring-counted" style={{ marginTop: 8, fontSize: 15, color: p.ink3 }}>{count}</Text>}
    </View>
  );
}

const MARKS = { here: 'check', coming: 'cloud-download', waiting: null } as const;

function Line({ name, state, wide }: ArrivingLine & { wide: boolean }) {
  const p = usePalette();
  const mark = MARKS[state];
  const size = wide ? 16 : 20;
  // A card's row on the iPhone; a plain line under the bar on the iPad.
  const row = wide ? { gap: 8, paddingVertical: 4 } : { gap: 12, minHeight: 44, paddingHorizontal: 16, paddingVertical: 8 };
  return (
    <View accessible accessibilityLabel={name} style={{ flexDirection: 'row', alignItems: 'center', ...row }}>
      <ByFirstLine line={22}>
        <View style={{ width: size }}>{mark ? <Icon name={mark} size={size} color={state === 'here' ? p.moss : p.ink3} /> : null}</View>
      </ByFirstLine>
      <Text style={{ flex: 1, fontSize: wide ? 15 : 17, lineHeight: 22, color: state === 'here' ? p.ink : p.ink3 }}>{name}</Text>
    </View>
  );
}

const listed = (names: readonly string[]) => (names.length < 2 ? names.join('') : `${names.slice(0, -1).join(', ')} y ${names[names.length - 1]}`);

/** What is here and what is coming, line by line; what waits shares one, counted on the iPhone and named on the iPad. */
export function ArrivingList({ lines, wide }: { lines: readonly ArrivingLine[]; wide: boolean }) {
  if (lines.length === 0) return null;
  const rest = lines.filter((line) => line.state === 'waiting');
  const others = rest.length === 1 ? phoneCloud.othersOne : fill(phoneCloud.others, { count: String(rest.length) });
  const shared = { name: wide ? listed(rest.map((line) => line.name)) : others, state: 'waiting' as const };
  const drawn = [...lines.filter((line) => line.state !== 'waiting'), ...(rest.length > 0 ? [shared] : [])].map((line, at) => <Line key={at} {...line} wide={wide} />);
  return wide ? (
    <View testID="bring-trees" style={{ marginTop: 12 }}>
      {drawn}
    </View>
  ) : (
    <Group testID="bring-trees" style={{ marginTop: 12 }}>
      {drawn}
    </Group>
  );
}
