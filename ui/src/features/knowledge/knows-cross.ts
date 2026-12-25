import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { es } from '../../copy/es';
import type { KnowsCell } from '../../engine/bindings';

const MARKS = { knows: 'si', suspects: 'medio', unaware: 'no' } as const;

/** One cross of the table: the circle, since when and whether that is still a draft. */
@Component({
  selector: 'vv-knows-cross',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <button type="button" class="cross" [attr.aria-label]="label()" [attr.data-on]="on() ? '' : null" (click)="pressed.emit()">
      <span class="vv-sabe" [attr.data-s]="mark()"></span>
      @if (since()) { <span>{{ since() }}</span> }
      @if (cell()?.draft) { <small>{{ copy.draft }}</small> }
    </button>
  `,
  styleUrl: './knows-cross.css',
})
export class KnowsCross {
  readonly cell = input<KnowsCell | undefined>(undefined);
  readonly label = input.required<string>();
  readonly on = input(false);
  readonly pressed = output<void>();
  protected readonly copy = es.whoKnows;
  protected readonly mark = computed(() => MARKS[this.cell()?.state ?? 'unaware']);
  protected readonly since = computed(() => {
    const cell = this.cell();
    return cell && cell.state !== 'unaware' ? cell.since ?? this.copy.always : '';
  });
}
