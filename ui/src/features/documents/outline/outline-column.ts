import { ChangeDetectionStrategy, Component, ViewEncapsulation, computed, inject, input } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { OutlineGroup, OutlineStation, OutlineUnit, OutlineView } from '../../../engine/bindings';
import { columnMeta, shapeOf } from '../../../rules/outline-views';
import { OutlineViewsStore } from '../../../state/outline-views.store';
import { WorkStore } from '../../../state/work.store';
import { BoardDrag } from './board-drag';
import { OutlineCard } from './outline-card';

/** What a column lists, in order: its eve, then each group's caption and its units, then the units in no group. */
type Entry = { kind: 'cap'; group: OutlineGroup } | { kind: 'unit'; unit: OutlineUnit };

/**
 * One station on the Tablero (DocEscaletaTablero): its number by state, its name, its day and how many units it has; its eve
 * and its units under their group's caption («7 · Iris»), the published ones left out on request; and «Añadir» at its foot,
 * which adds a unit through the tree's own path. A part dropped on a caption goes into that group; on the column's foot,
 * into its last group.
 */
@Component({
  selector: 'vv-outline-column',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [KiIcon, OutlineCard],
  template: `
    <section class="dt-col" [attr.aria-label]="station().heading" [attr.data-station]="station().id" (dragover)="over($event, target())" (drop)="dropped($event)">
      <div class="dt-colh"><span class="dt-n" [attr.data-st]="shape()">{{ station().number ?? at() + 1 }}</span><b>{{ station().name }}</b><span>{{ meta() }}</span></div>
      @for (entry of entries(); track entry.kind === 'cap' ? entry.group.id : entry.unit.id) {
        @if (entry.kind === 'cap') {
          <div class="dt-cap" [attr.data-group]="entry.group.id" (dragover)="over($event, entry.group.id)" (drop)="dropped($event)">
            @if (entry.group.narrator) {
              <span class="vv-pov" [attr.data-h]="entry.group.tone ?? 0">{{ entry.group.number ?? entry.group.label }} · {{ entry.group.narrator }}</span>
            } @else {
              <span>{{ entry.group.label }}</span>
            }
          </div>
        } @else {
          <vv-outline-card [outline]="outline()" [unit]="entry.unit" [workId]="workId()" />
        }
        @if (entry.kind === 'cap' && into(entry.group.id)) {
          <div class="dt-drop" aria-hidden="true"></div>
        }
      }
      @if (into(station().id)) {
        <div class="dt-drop" aria-hidden="true"></div>
      }
      <button type="button" class="dt-add" (click)="add()"><ki-icon name="plus" aria-hidden="true" />{{ addLabel() }}</button>
    </section>
  `,
})
export class OutlineColumn {
  readonly workId = input.required<string>();
  readonly outline = input.required<OutlineView>();
  readonly station = input.required<OutlineStation>();
  /** Its place, for a station with no number. */
  readonly at = input(0);
  private readonly views = inject(OutlineViewsStore);
  private readonly work = inject(WorkStore);
  private readonly drag = inject(BoardDrag);
  protected readonly shape = computed(() => shapeOf(this.station().state));
  protected readonly meta = computed(() => columnMeta(this.station(), this.outline()));
  protected readonly addLabel = computed(() => fill(es.outlineViews.add, { noun: this.outline().unitType.noun }));
  /** Where the column's foot drops and adds into: its last group, or the station itself. */
  protected readonly target = computed(() => this.station().groups.at(-1)?.id ?? this.station().id);

  protected readonly entries = computed((): Entry[] => {
    const station = this.station();
    const shown = station.units.filter((unit) => !(this.views.hidePublished() && unit.state === 'published'));
    const entries: Entry[] = shown.filter((unit) => unit.eve).map((unit) => ({ kind: 'unit', unit }));
    station.groups.forEach((group, at) => {
      entries.push({ kind: 'cap', group });
      for (const unit of shown) if (!unit.eve && unit.group === at) entries.push({ kind: 'unit', unit });
    });
    for (const unit of shown) if (!unit.eve && unit.group === null) entries.push({ kind: 'unit', unit });
    return entries;
  });

  protected into(id: string): boolean {
    const drop = this.drag.drop();
    return drop !== null && 'into' in drop && drop.into === id;
  }

  /** Over a group's caption, or the column's foot: the part goes in at the end. */
  protected over(event: DragEvent, id: string): void {
    if (!this.drag.dragging()) return;
    event.preventDefault();
    event.stopPropagation();
    this.drag.drop.set({ into: id });
  }

  protected dropped(event: DragEvent): void {
    event.preventDefault();
    event.stopPropagation();
    this.drag.dropped();
  }

  /** «Añadir»: a new unit in the column's last group, or in the station, by the tree's own path. */
  protected add(): void {
    const work = this.work.work();
    const parent = work?.nodes.find((row) => row.id === this.target());
    if (!work || !parent) return;
    void this.work.addBranch({
      parent: { id: parent.id, label: parent.label, number: parent.numberText ?? '', level: parent.level, folder: parent.folder },
      level: work.types.find((kind) => kind.id === this.outline().unitType.id) ?? null,
      suggested: true,
    });
  }
}
