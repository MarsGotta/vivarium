import { ChangeDetectionStrategy, Component, ViewEncapsulation, computed, inject, input, signal } from '@angular/core';
import { es } from '../../../copy/es';
import type { OutlineView } from '../../../engine/bindings';
import { visibleLines } from '../../../rules/documents/outline-views';
import { OutlineViewsStore } from '../../../state/documents/outline-views.store';

/** Under the Índice of another species: what its two marks say, and which of the author's roots are drawn as lines. */
@Component({
  selector: 'vv-outline-lines-legend',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  template: `
    <div class="de-foot">
      <span><i class="de-mk" data-v="2"></i>{{ copy.explained }}</span>
      <span><i class="de-mk" data-v="1"></i>{{ copy.comesUp }}</span>
      @if (outline().lines.length) {
        <button type="button" class="vv-plain de-choose" [attr.aria-expanded]="open()" (click)="open.set(!open())">{{ copy.ownLines }}</button>
      }
    </div>
    @if (open()) {
      <div class="de-chips" role="group" [attr.aria-label]="copy.threadsLabel">
        @for (line of outline().lines; track line.root; let at = $index) {
          <button type="button" class="vv-chip de-chip" [attr.aria-pressed]="visible().includes(at)" (click)="toggle(line.root)">{{ line.name }}</button>
        }
      </div>
    }
  `,
})
export class OutlineLinesLegend {
  readonly workId = input.required<string>();
  readonly outline = input.required<OutlineView>();
  protected readonly copy = es.outlineViews;
  private readonly views = inject(OutlineViewsStore);
  protected readonly open = signal(false);
  protected readonly visible = computed(() => visibleLines(this.outline().lines, this.views.chosenLines(this.workId())));

  protected toggle(root: string): void {
    const drawn = this.visible().map((at) => this.outline().lines[at]?.root ?? '');
    this.views.toggleLine(this.workId(), root, drawn);
  }
}
