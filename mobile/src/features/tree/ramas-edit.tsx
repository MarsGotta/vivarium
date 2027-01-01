// «Editar» in Ramas: a handle at the right of each branch that can move, to drag it among its siblings. A published one has none.
import { es } from '@ui/copy/es';
import { cloneElement, useRef, type ReactElement } from 'react';
import { View } from 'react-native';

import { outcomeOfCall } from '../../space/reviewed';
import { useSpace } from '../../space/space-context';
import { dropOf, type BranchRow } from './ramas';
import { Group, Row } from '../../ui/kit';
import { Handle } from '../../ui/sortable';

const ROW = 44;

/** A row of the group, measured; the group's separator goes through to it. */
function Measured({ children, measure, separator }: { children: ReactElement<{ separator?: number }>; measure: (height: number) => void; separator?: number }) {
  return <View onLayout={(event) => measure(event.nativeEvent.layout.height)}>{cloneElement(children, { separator })}</View>;
}

/** Moves a branch as dragged. When it could not be moved, the tree is read again and the list shows it as it is. */
function useMove(rows: readonly BranchRow[]) {
  const { space, current, reload } = useSpace();
  const heights = useRef(new Map<string, number>());
  const move = (id: string, dy: number) => {
    const drop = dropOf(rows, (row) => heights.current.get(row) ?? ROW, id, dy);
    if (!drop || !space || !current) return;
    if (outcomeOfCall(() => space.moveBranch(current.id, id, JSON.stringify(drop))).kind !== 'done') reload();
  };
  /** One place up or down among its siblings. */
  const step = (row: BranchRow, by: number) => {
    const siblings = rows.filter((one) => one.parentId === row.parentId);
    const target = siblings[siblings.findIndex((one) => one.id === row.id) + by];
    if (!target) return;
    const tops = (id: string) => rows.slice(0, rows.findIndex((one) => one.id === id)).reduce((sum, one) => sum + (heights.current.get(one.id) ?? ROW), 0);
    move(row.id, tops(target.id) - tops(row.id));
  };
  return { move, step, measure: (id: string) => (height: number) => void heights.current.set(id, height) };
}

export function EditRows({ rows, toggle }: { rows: readonly BranchRow[]; toggle: (row: BranchRow) => void }) {
  const { move, step, measure } = useMove(rows);
  return (
    <Group testID="branch-rows">
      {rows.map((row) => (
        <Measured key={row.id} measure={measure(row.id)}>
          <Row
            indent={row.depth === 0 ? undefined : row.depth === 1 ? 1 : 2}
            strong={row.strong}
            title={row.label}
            chevron={row.container ? (row.open ? 'down' : 'right') : undefined}
            onPress={row.container ? () => toggle(row) : undefined}
            trailing={row.movable ? <Handle label={row.label || es.roots.name} testID={`move-${row.id}`} drag={(dy) => move(row.id, dy)} step={(by) => step(row, by)} /> : undefined}
            testID={`row-${row.id}`}
          />
        </Measured>
      ))}
    </Group>
  );
}
