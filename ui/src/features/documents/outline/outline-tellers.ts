import { ChangeDetectionStrategy, Component, ViewEncapsulation, computed, input } from '@angular/core';
import { es } from '../../../copy/es';
import type { OutlineUnit, OutlineView } from '../../../engine/bindings';
import { tellers } from '../../../rules/documents/outline-edit';
import { OutlineNarratorTag } from './outline-narrator';

/** Who narrates the unit whose card is open on the Tablero (DocEscaletaTablero): a chip for each who already tells the work, and «Otra persona…». */
@Component({
  selector: 'vv-outline-tellers',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [OutlineNarratorTag],
  template: `
    @for (name of names(); track name) {
      <button type="button" class="vv-chip" [attr.aria-pressed]="name === unit().narrator" (click)="another.pick(name)">{{ name }}</button>
    }
    <vv-outline-narrator #another [outline]="outline()" [unit]="unit()" [beside]="names()" />
  `,
  styles: 'vv-outline-tellers { display: flex; flex-wrap: wrap; gap: 4px; }',
  host: { role: 'group', '[attr.aria-label]': 'copy.otherPersonLabel' },
})
export class OutlineTellers {
  readonly outline = input.required<OutlineView>();
  readonly unit = input.required<OutlineUnit>();
  protected readonly copy = es.outlineViews;
  protected readonly names = computed(() => tellers(this.outline(), this.unit()));
}
