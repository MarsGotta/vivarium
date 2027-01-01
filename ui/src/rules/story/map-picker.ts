// The rows of the map's scope picker: scopes grouped under the branch they sit in, the current one checked,
// the ones with nothing to show greyed, and the groups older than the current one folded into a range.
import type { MapGroup } from '../../engine/bindings';

export type PickerWord = 'draft' | 'empty' | null;

export type PickerRow =
  | { readonly kind: 'heading'; readonly label: string }
  | { readonly kind: 'option'; readonly group: MapGroup; readonly current: boolean; readonly word: PickerWord; readonly disabled: boolean }
  | { readonly kind: 'range'; readonly parent: string; readonly first: MapGroup; readonly last: MapGroup };

function word(group: MapGroup): PickerWord {
  if (!group.hasMentions) return 'empty';
  return group.draft ? 'draft' : null;
}

/** The label of a range's end without what it shares with its start: «Capítulo 1» and «Capítulo 5» give «5». */
export function rangeEnd(first: string, last: string): string {
  const before = first.split(' ');
  const after = last.split(' ');
  let shared = 0;
  while (shared < before.length - 1 && before[shared] === after[shared]) shared += 1;
  return after.slice(shared).join(' ');
}

/**
 * `expanded` holds the parents whose folded range the author opened. The current parent comes first, then
 * the later ones in order, then the older ones, nearest first, each folded into one row unless it is open.
 */
export function pickerRows(groups: readonly MapGroup[], current: string | undefined, expanded: ReadonlySet<string>): PickerRow[] {
  const at = groups.findIndex((group) => group.id === current);
  const parent = at < 0 ? null : groups[at].parentLabel;
  const blocks: { parent: string | null; groups: MapGroup[]; older: boolean }[] = [];
  groups.forEach((group, index) => {
    const older = at >= 0 && index < at && group.parentLabel !== parent;
    const last = blocks.at(-1);
    if (last && last.parent === group.parentLabel && last.older === older) last.groups.push(group);
    else blocks.push({ parent: group.parentLabel, groups: [group], older });
  });
  const ordered = [...blocks.filter((block) => !block.older), ...blocks.filter((block) => block.older).reverse()];
  return ordered.flatMap((block): PickerRow[] => {
    const heading: PickerRow[] = block.parent ? [{ kind: 'heading', label: block.parent }] : [];
    if (block.older && block.parent && !expanded.has(block.parent)) {
      return [...heading, { kind: 'range', parent: block.parent, first: block.groups[0], last: block.groups[block.groups.length - 1] }];
    }
    return [...heading, ...block.groups.map((group): PickerRow => {
      const state = word(group);
      return { kind: 'option', group, current: group.id === current, word: state, disabled: state === 'empty' && group.id !== current };
    })];
  });
}
