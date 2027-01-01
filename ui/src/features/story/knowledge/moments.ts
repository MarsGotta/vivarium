import { ChangeDetectionStrategy, Component, computed, input, output, signal } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { fill } from '../../../copy/es';
import { discoveries as copy } from '../../../copy/discoveries';
import type { Discoveries } from '../../../engine/bindings';
import { type Row, type Whose, glances, groups, nameOf, partLabel } from '../../../rules/story/discoveries';
import { DiscoveryGlances } from './glances';
import { DiscoveryMenu } from './menu';
import { DiscoveryRow } from './row';
import type { Act } from './selection';

/** Where the dragged moment would fall. */
interface Target {
  readonly key: string;
  readonly edge: 'on' | 'above' | 'below';
  readonly parts: readonly number[];
}

function edgeOf(event: DragEvent): Target['edge'] {
  const box = (event.currentTarget as HTMLElement).getBoundingClientRect();
  const down = (event.clientY - box.top) / box.height;
  if (down >= 0 && down < 0.3) return 'above';
  return down > 0.7 && down <= 1 ? 'below' : 'on';
}

/** «Momentos»: each time somebody finds something out, by when it happens. */
@Component({
  selector: 'vv-discovery-moments',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [DiscoveryGlances, DiscoveryMenu, DiscoveryRow, KiIcon],
  templateUrl: './moments.html',
  styleUrl: './moments.css',
})
export class DiscoveryMoments {
  readonly read = input.required<Discoveries>();
  readonly whose = input<Whose>(null);
  /** The row the panel is open on. */
  readonly chosen = input<string | null>(null);
  /** The key of the row whose change could not be saved. */
  readonly unsaved = input<string | null>(null);
  readonly act = output<Act>();
  protected readonly copy = copy;
  protected readonly pastOpen = signal(false);
  protected readonly groups = computed(() => groups(this.read(), this.whose()));
  protected readonly glances = computed(() => glances(this.read(), this.whose()));
  protected readonly nothing = computed(() => {
    if (this.groups().length || this.glances().length) return '';
    const whose = this.whose();
    if (!whose) return '';
    return fill(copy.nothing, { name: nameOf(this.read(), whose) });
  });
  protected readonly done = computed(
    () => this.whose() === null && this.groups().every((group) => group.id === 'past') && this.groups().length > 0,
  );
  /** The row being dragged, and the one it would fall on. */
  private readonly dragged = signal<Row | null>(null);
  protected readonly over = signal<Target | null>(null);
  protected readonly menu = signal<{ row: Row; x: number; y: number; from: HTMLElement } | null>(null);

  /** A click leaves the focus on the row, which the app's webview does not do by itself: the arrows go on from it. */
  protected pick(row: Row, event?: Event): void {
    (event?.currentTarget as HTMLElement | null)?.focus();
    this.menu.set(null);
    this.act.emit({ kind: 'open', row });
  }

  protected there(row: Row, part: number): Row {
    return { ...row, at: part };
  }

  protected removeLabel(row: Row): string {
    return fill(copy.remove, { name: nameOf(this.read(), row.who[0] ?? '') });
  }

  protected showMenu(event: MouseEvent, row: Row): void {
    if (!row.pending) return;
    event.preventDefault();
    this.menu.set({ row, x: event.clientX, y: event.clientY, from: event.currentTarget as HTMLElement });
  }

  protected choose(kind: 'open' | 'root' | 'remove'): void {
    const row = this.menu()?.row;
    this.menu.set(null);
    if (row) this.act.emit({ kind, row });
  }

  protected keys(event: KeyboardEvent, row: Row): void {
    if (event.key === 'Enter' && (event.metaKey || event.ctrlKey)) {
      event.preventDefault();
      this.act.emit({ kind: row.pending ? 'root' : 'sentence', row });
    }
  }

  protected drag(event: DragEvent, row: Row): void {
    event.dataTransfer?.setData('text/plain', row.title);
    this.dragged.set(row);
  }

  protected hover(event: DragEvent, row: Row): void {
    if (!this.dragged() || row.at === null) return;
    event.preventDefault();
    this.over.set(this.target(event, row));
  }

  protected drop(event: DragEvent, row: Row): void {
    event.preventDefault();
    const moved = this.dragged();
    const target = row.at === null ? null : this.target(event, row);
    this.end();
    const [only] = target?.parts ?? [];
    if (!moved || !target || only === undefined) return;
    if (target.parts.length === 1) this.act.emit({ kind: 'place', row: moved, part: only });
    else this.act.emit({ kind: 'ask', row: moved, parts: target.parts, x: event.clientX, y: event.clientY });
  }

  protected falls(at: Target): string {
    return partLabel(this.read(), at.parts[0] ?? null);
  }

  /** Near an edge of a row it falls between that row and its neighbour, when there are parts in between. */
  private target(event: DragEvent, row: Row): Target {
    const edge = edgeOf(event);
    const between = edge === 'on' ? [] : this.between(row, edge);
    return between.length ? { key: row.key, edge, parts: between } : { key: row.key, edge: 'on', parts: [row.at ?? 0] };
  }

  private between(row: Row, edge: 'above' | 'below'): number[] {
    const rows = this.groups()
      .filter((group) => group.id === 'now' || group.id === 'coming')
      .flatMap((group) => group.rows)
      .filter((one) => one.key !== this.dragged()?.key);
    const at = rows.findIndex((one) => one.key === row.key);
    if (at < 0 || row.at === null) return [];
    const from = edge === 'above' ? (rows[at - 1]?.at ?? this.read().here ?? -1) : row.at;
    const to = edge === 'above' ? row.at : (rows[at + 1]?.at ?? this.read().parts.length);
    return Array.from({ length: Math.max(to - from - 1, 0) }, (_, index) => from + index + 1);
  }

  protected end(): void {
    this.dragged.set(null);
    this.over.set(null);
  }
}
