import { ChangeDetectionStrategy, Component, ElementRef, ViewEncapsulation, afterNextRender, computed, inject, input, output, signal, viewChild } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { agree, es, fill } from '../../../copy/es';
import type { OutlineView, ThreadAt } from '../../../engine/bindings';
import { nextStrength } from '../../../rules/documents/outline-edit';
import { OutlineEditStore } from '../../../state/documents/outline-edit.store';

/**
 * A new thread (EscaletaEstados, «Un hilo nuevo»): its name and a press on each station where it is. One press it shows,
 * two it weighs, three it is a key moment, four takes it away.
 */
@Component({
  selector: 'vv-outline-thread-form',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [KiButton, KiIcon],
  template: `
    <form class="de-thread" [attr.aria-label]="copy.addThread" (submit)="add($event)" (keydown.escape)="closed.emit()">
      <input #field class="de-input" type="text" [attr.aria-label]="copy.threadName" [value]="name()" (input)="name.set(field.value)" />
      <p>{{ where() }}</p>
      <div class="de-picks">
        @for (pick of picks(); track pick.station) {
          <button type="button" class="vv-plain de-pick" [attr.aria-label]="pick.label" (click)="press(pick.station)">
            <span class="vv-meta">{{ pick.number }}</span>
            <span class="de-lane">
              @if (pick.strength === 3) {
                <span class="de-key"><ki-icon name="key-round" aria-hidden="true" /></span>
              } @else {
                <span class="de-mk" [attr.data-v]="pick.strength"></span>
              }
            </span>
          </button>
        }
      </div>
      <div class="de-buttons">
        <ki-button class="de-add-thread" type="button" variant="secondary" size="sm" [disabled]="!name().trim()" (click)="add($event)">{{ copy.addThread }}</ki-button>
        <ki-button type="button" variant="quaternary" size="sm" (click)="closed.emit()">{{ copy.cancel }}</ki-button>
      </div>
    </form>
  `,
})
export class OutlineThreadForm {
  readonly outline = input.required<OutlineView>();
  readonly closed = output<void>();
  protected readonly copy = es.outlineViews;
  private readonly edit = inject(OutlineEditStore);
  private readonly field = viewChild.required<ElementRef<HTMLInputElement>>('field');
  protected readonly name = signal('');
  private readonly strengths = signal<ReadonlyMap<string, number>>(new Map());
  protected readonly where = computed(() => {
    const type = this.outline().stationType;
    return fill(agree(this.copy.threadWhere, type.gender), { stations: type.plural });
  });
  protected readonly picks = computed(() =>
    this.outline().stations.map((station, at) => {
      const strength = this.strengths().get(station.id) ?? 0;
      const word = strength ? (this.outline().markWords[strength - 1] ?? '') : this.copy.threadNowhere;
      return { station: station.id, number: station.number ?? at + 1, strength, label: fill(this.copy.threadAt, { station: station.heading, word }) };
    }),
  );

  constructor() {
    afterNextRender(() => this.field().nativeElement.focus());
  }

  protected press(station: string): void {
    this.strengths.update((all) => new Map(all).set(station, nextStrength(all.get(station) ?? 0)));
  }

  protected add(event: Event): void {
    event.preventDefault();
    const name = this.name().trim();
    if (!name) return;
    const marks: ThreadAt[] = [...this.strengths()].filter(([, strength]) => strength > 0).map(([station, strength]) => ({ station, strength }));
    void this.edit.change({ kind: 'thread', name, marks });
    this.closed.emit();
  }
}
