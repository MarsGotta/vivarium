import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiIcon, KiIconButton } from '@kimen/angular';
import { es } from '../copy/es';

/**
 * The detail of what the author pressed on a view, at its right (ComoSeUsa): what it is over its name, then what the view puts
 * in it, and the way to it. The view stays as it was. Escape and the cross close it; ⌘↵ goes to the thing.
 */
@Component({
  selector: 'vv-side',
  host: { '(keydown.escape)': 'closed.emit()', '(keydown.meta.enter)': 'went.emit()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiIconButton],
  template: `
    <aside class="vv-side" [attr.aria-label]="label() || copy.detail">
      <header>
        @if (initials()) { <span class="vv-ini" aria-hidden="true">{{ initials() }}</span> }
        <div class="title">
          @if (over()) { <p class="vv-meta">{{ over() }}</p> }
          <h2>{{ heading() }}</h2>
        </div>
        <ki-icon-button variant="quaternary" size="xs" [label]="copy.close" (click)="closed.emit()"><ki-icon name="x" /></ki-icon-button>
      </header>
      <ng-content />
    </aside>
  `,
  styles: `
    :host { display: contents; }

    header { display: flex; align-items: flex-start; gap: var(--vv-s2); }
    .title { flex: 1; min-width: 0; }
  `,
})
export class Side {
  readonly heading = input.required<string>();
  /** What it is, small over its name: its type, or what it sits in. */
  readonly over = input('');
  readonly label = input('');
  /** Whose it is, as initials in a circle before the name. */
  readonly initials = input('');
  readonly closed = output<void>();
  /** ⌘↵ inside the detail. */
  readonly went = output<void>();
  protected readonly copy = es.views;
}
