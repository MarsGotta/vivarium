import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';

/** Where the result she opened stands among those of the search. */
export interface StripState {
  readonly words: string;
  readonly at: number;
  readonly total: number;
}

/** The strip that keeps the search on over the place a result took her to (BuscarAbierto, E92). */
@Component({
  selector: 'vv-search-strip',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton],
  template: `
    @if (strip(); as on) {
      <div class="vv-back" role="region" [attr.aria-label]="copy.label">
        <ki-button variant="quaternary" size="sm" (click)="back.emit()"><ki-icon slot="start" name="chevron-left" />{{ copy.back }}</ki-button>
        <span class="position" role="status">{{ position() }}</span>
        <ki-button variant="quaternary" size="sm" [disabled]="on.at <= 1" (click)="stepped.emit(-1)">{{ copy.previous }}</ki-button>
        <ki-button variant="quaternary" size="sm" [disabled]="on.at >= on.total" (click)="stepped.emit(1)">{{ copy.next }}</ki-button>
        <ki-icon-button variant="quaternary" size="sm" [label]="copy.leave" (click)="left.emit()"><ki-icon name="x" /></ki-icon-button>
      </div>
    }
  `,
  styles: `
    :host { display: block; min-width: 0; }
    .position { flex: 1; min-width: 0; overflow: hidden; text-align: center; text-overflow: ellipsis; white-space: nowrap; }
  `,
})
export class SearchStrip {
  readonly strip = input.required<StripState | null>();
  readonly back = output<void>();
  readonly stepped = output<number>();
  readonly left = output<void>();
  protected readonly copy = es.search.strip;
  protected readonly position = computed(() => {
    const on = this.strip();
    return on ? fill(this.copy.position, { words: on.words, at: String(on.at), total: String(on.total) }) : '';
  });
}
