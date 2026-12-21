// Entregas: one planned day for each part, month by month. It only shows: no reminders, no streaks, and a day that passes looks like any other.
import { router } from 'expo-router';
import { Text, View } from 'react-native';

import { useRead } from '../lib/use-read';
import { useWork } from '../lib/use-work';
import { today } from '../model/clock';
import { deliveryMonths, type DeliveryMonth, type DeliveryRow } from '../model/cuaderno';
import { deliveriesCopy, notebook } from '../model/notebook-copy';
import { usePalette } from '../theme/palette';
import { Foot, Group, Sec } from '../ui/kit';
import { Page, Quiet } from '../ui/page';
import type { Calendar } from '@engine/bindings';

/** `.vv-st`: 9 points with a ring; half filled for a draft, filled once the text is sealed, empty while it is still to be written. */
function StateDot({ kind }: { kind: DeliveryRow['dot'] }) {
  const p = usePalette();
  return (
    <View style={{ width: 9, height: 9, borderRadius: 4.5, borderWidth: 1.5, borderColor: p.ink3, overflow: 'hidden', flexDirection: 'row' }}>
      {kind === 'pub' ? <View style={{ flex: 1, backgroundColor: p.ink3 }} /> : null}
      {kind === 'bor' ? <View style={{ width: 3, backgroundColor: p.ink3 }} /> : null}
    </View>
  );
}

/** `.vm-row.vm-cal`: the day and its weekday, the part and its state, and the dot. */
function Day({ row, first }: { row: DeliveryRow; first: boolean }) {
  const p = usePalette();
  return (
    <View
      testID={`delivery-${row.id}`}
      accessibilityState={{ selected: row.today }}
      style={{ minHeight: 44, paddingVertical: 10, paddingHorizontal: 16, flexDirection: 'row', alignItems: 'center', gap: 10, backgroundColor: row.today ? p.mossTint : 'transparent' }}
    >
      {first ? null : <View style={{ position: 'absolute', top: 0, left: 16, right: 0, height: 1, backgroundColor: p.line }} />}
      <View style={{ width: 44, alignItems: 'center' }}>
        <Text style={{ fontSize: 20, fontWeight: '500', color: p.ink, fontVariant: ['tabular-nums'] }}>{row.day}</Text>
        {row.weekday ? <Text style={{ fontSize: 11, fontWeight: '600', color: p.ink3, textTransform: 'uppercase' }}>{row.weekday}</Text> : null}
      </View>
      <View style={{ flex: 1 }}>
        <Text style={{ fontSize: 17, lineHeight: 22, color: p.ink }}>{row.name}</Text>
        <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{row.state}</Text>
      </View>
      <StateDot kind={row.dot} />
    </View>
  );
}

export function Deliveries() {
  const { space, work, view } = useWork();
  const read = useRead<DeliveryMonth[]>(
    space && work && view
      ? () => {
          const calendar = JSON.parse(space.workCalendar(work.id)) as Calendar;
          const nodes = new Map(view.nodes.map((node) => [node.id, node] as const));
          const words = new Map<string, number>();
          const wordsOf = (id: string): number => {
            const known = words.get(id);
            if (known !== undefined) return known;
            const count = space.partWords(work.id, id);
            words.set(id, count);
            return count;
          };
          return deliveryMonths(calendar, wordsOf, (id) => nodes.get(id)?.level.gender ?? 'feminine', today());
        }
      : null,
    [space, work?.id, view],
  );
  return (
    <Page testID="deliveries" title={notebook.deliveries} back={{ label: notebook.back, onPress: () => router.navigate('/cuaderno') }} max={640}>
      <Foot style={{ marginTop: 0, marginHorizontal: 4, marginBottom: 12 }}>{deliveriesCopy.note}</Foot>
      {read.value ? (
        read.value.length > 0 ? (
          read.value.map((month) => (
            <View key={month.title}>
              <Sec>{month.title}</Sec>
              <Group>
                {month.rows.map((row, index) => (
                  <Day key={row.id} row={row} first={index === 0} />
                ))}
              </Group>
            </View>
          ))
        ) : (
          <Quiet>{deliveriesCopy.empty}</Quiet>
        )
      ) : read.failed ? (
        <Quiet>{notebook.failed}</Quiet>
      ) : null}
    </Page>
  );
}
