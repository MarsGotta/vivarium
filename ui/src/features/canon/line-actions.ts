import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';

/** What is done with the line she chose: quote it, keep it in a root, copy it or, on a page, underline it. */
@Component({
  selector: 'vv-line-actions',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon],
  template: `
    <div class="vv-pop actions" role="toolbar" [attr.aria-label]="label()">
      @if (cite()) { <ki-button variant="quaternary" size="xs" (click)="acted.emit('cite')"><ki-icon slot="start" name="quote" />{{ citeWords() }}</ki-button> }
      <ki-button variant="quaternary" size="xs" (click)="acted.emit('root')"><ki-icon slot="start" name="network" />{{ copy.addToRoot }}</ki-button>
      <ki-button variant="quaternary" size="xs" (click)="acted.emit('copy')"><ki-icon slot="start" name="copy" />{{ copy.copy }}</ki-button>
      @if (underlined() !== null) { <ki-button variant="quaternary" size="xs" (click)="acted.emit('underline')"><ki-icon slot="start" name="underline" />{{ underlineWords() }}</ki-button> }
    </div>
  `,
  styles: ':host { display: block; width: max-content; max-width: 100%; } .actions { display: flex; flex-wrap: wrap; gap: var(--vv-s1); padding: var(--vv-s1); }',
})
export class LineActions {
  readonly cite = input('');
  readonly label = input('');
  /** Whether the line is underlined; null where lines are not underlined. */
  readonly underlined = input<boolean | null>(null);
  readonly acted = output<'cite' | 'root' | 'copy' | 'underline'>();
  protected readonly copy = es.material;
  protected readonly underlineWords = computed(() => (this.underlined() ? this.copy.underlineOff : this.copy.underline));

  protected citeWords(): string {
    return fill(this.copy.cite, { part: this.cite() });
  }
}
