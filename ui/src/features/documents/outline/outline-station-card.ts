import { ChangeDetectionStrategy, Component, ElementRef, ViewEncapsulation, afterNextRender, computed, inject, input, output, signal } from '@angular/core';
import { KiIcon, KiIconButton, KiMenu, KiMenuItem } from '@kimen/angular';
import { agree, es, fill } from '../../../copy/es';
import type { OutlineStation, OutlineView } from '../../../engine/bindings';
import { OutlineEditStore } from '../../../state/documents/outline-edit.store';
import { QuestionDialog } from '../../../shared/question-dialog';

/**
 * The card of a station, beside it (EscaletaEstados, «Editar un episodio»): its name, what it tells and the day it starts,
 * each saved as it is left, and under «…» Duplicar, Mover and Eliminar. Deleting asks first, as the navigator does.
 */
@Component({
  selector: 'vv-outline-station-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [KiIcon, KiIconButton, KiMenu, KiMenuItem, QuestionDialog],
  host: { '(keydown.escape)': 'close()', '(document:pointerdown)': 'outside($event)' },
  template: `
    <section class="de-station" [attr.data-stands-for]="station().id" [attr.aria-label]="station().heading">
      <label>{{ copy.stationName }}<input #name class="de-input" data-field="name" type="text" [value]="station().name" (change)="save({ name: name.value })" (keydown.enter)="name.blur()" /></label>
      <label>{{ copy.stationSummary }}<input #summary class="de-input de-prose" data-field="summary" type="text" [value]="station().summary" (change)="save({ summary: summary.value })" (keydown.enter)="summary.blur()" /></label>
      <label>{{ copy.stationStarts }}<input #day class="de-input" data-field="day" type="date" [value]="station().from ?? ''" (change)="save({ day: day.value })" /></label>
      <div class="de-station-foot">
        <ki-icon-button id="outline-station-more" variant="quaternary" size="xs" [label]="copy.stationMore" aria-haspopup="menu"><ki-icon name="ellipsis" /></ki-icon-button>
        <ki-menu anchor="outline-station-more" [label]="copy.stationMore">
          <ki-menu-item value="duplicate" (click)="duplicate()">{{ copy.duplicate }}</ki-menu-item>
          <ki-menu-item value="up" (click)="move('up')">{{ copy.moveBefore }}</ki-menu-item>
          <ki-menu-item value="down" (click)="move('down')">{{ copy.moveAfter }}</ki-menu-item>
          <ki-menu-item value="remove" (click)="asking.set(true)">{{ copy.remove }}</ki-menu-item>
        </ki-menu>
      </div>
    </section>
    @if (asking()) {
      <vv-question-dialog dress="vv-board-dlg de-ask" [heading]="removeTitle()" [cancel]="copy.cancel" [confirm]="copy.remove" tone="danger" (kept)="asking.set(false)" (confirmed)="remove()">
        <p>{{ removeBody() }}</p>
      </vv-question-dialog>
    }
  `,
  styles: `
    /* The small question of a deletion (PropEstados), as the navigator draws its own. Kimen multiplies each room by its
       density, so none is a bare 0. */
    ki-dialog.vv-board-dlg.de-ask {
      --ki-dialog-min-width: 352px;
      --ki-dialog-max-width: 352px;
      --ki-dialog-radius: var(--vv-r-lg);
      --ki-dialog-shadow: var(--vv-shadow-pop);
      --ki-dialog-heading-font-family: var(--vv-font-ui);
      --ki-dialog-heading-font-size: 14px;
      --ki-dialog-heading-line-height: 20px;
      --ki-dialog-heading-font-weight: 600;
      --ki-dialog-heading-padding-block-start: 16px;
      --ki-dialog-heading-padding-block-end: 0px;
      --ki-dialog-heading-padding-inline: 16px;
      --ki-dialog-body-padding-block-start: 6px;
      --ki-dialog-body-padding-block-end: 0px;
      --ki-dialog-body-padding-inline: 16px;
      --ki-dialog-footer-padding-block-start: 14px;
      --ki-dialog-footer-padding-block-end: 16px;
      --ki-dialog-footer-padding-inline: 16px;
      --ki-dialog-gap: 6px;
      font-family: var(--vv-font-ui);
    }
    ki-dialog.de-ask::part(heading) { text-align: start; }
    ki-dialog.de-ask::part(body) { text-align: start; font-size: 13px; line-height: 20px; font-weight: 400; color: var(--vv-ink-2); }
    ki-dialog.de-ask p { margin: 0; }
  `,
})
export class OutlineStationCard {
  readonly outline = input.required<OutlineView>();
  readonly station = input.required<OutlineStation>();
  readonly closed = output<void>();
  protected readonly copy = es.outlineViews;
  private readonly edit = inject(OutlineEditStore);
  private readonly element = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
  protected readonly asking = signal(false);
  protected readonly removeTitle = computed(() => fill(es.branchDelete.titleElsewhere, { place: this.station().heading }));
  protected readonly removeBody = computed(() => agree(es.branchDelete.body, this.outline().stationType.gender));

  constructor() {
    afterNextRender(() => {
      this.element.querySelector<HTMLInputElement>('input')?.focus();
      // The heading stands near the foot of the window: the page moves until the whole card is in view.
      this.element.querySelector('.de-station')?.scrollIntoView({ block: 'nearest' });
    });
  }

  protected save(changed: { name?: string; summary?: string; day?: string }): void {
    void this.edit.change({
      kind: 'station',
      station: this.station().id,
      name: changed.name ?? null,
      summary: changed.summary ?? null,
      day: changed.day || null,
    });
  }

  protected duplicate(): void {
    void this.edit.change({ kind: 'duplicate', station: this.station().id });
    this.closed.emit();
  }

  protected move(kind: 'up' | 'down'): void {
    void this.edit.move(this.station().id, { kind });
    this.closed.emit();
  }

  protected remove(): void {
    this.asking.set(false);
    void this.edit.change({ kind: 'remove', station: this.station().id });
    this.closed.emit();
  }

  /** Leaving the field saves it; the card closes. */
  protected close(): void {
    if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
    this.closed.emit();
  }

  protected outside(event: Event): void {
    const path = event.composedPath();
    const own = path.includes(this.element) || path.some((node) => node instanceof Element && node.matches('ki-dialog, ki-menu, .de-edit-station'));
    if (!own) this.close();
  }
}
