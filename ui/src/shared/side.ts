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
    <aside class="vv-side" [attr.data-look]="look()" [attr.aria-label]="label() || copy.detail">
      <header>
        @if (icon()) { <ki-icon class="kind" [name]="icon()" aria-hidden="true" /> }
        @if (initials()) { <span class="vv-ini" aria-hidden="true">{{ initials() }}</span> }
        <div class="title">
          @if (over()) { <p class="vv-meta">{{ over() }}</p> }
          @if (heading()) { <h2>{{ heading() }}</h2> }
          @if (state()) { <span class="state" [attr.data-stressed]="stressed() ? '' : null">{{ state() }}</span> }
        </div>
        @if (closable()) {
          <ki-icon-button variant="quaternary" size="xs" [label]="closeLabel() || copy.close" (click)="closed.emit()"><ki-icon name="x" /></ki-icon-button>
        }
      </header>
      <ng-content />
    </aside>
  `,
  styles: `
    :host { display: contents; }

    header { display: flex; align-items: flex-start; gap: var(--vv-s2); }
    .title { flex: 1; min-width: 0; }
    .kind { flex: none; width: 16px; height: 16px; margin-top: 2px; color: var(--vv-moss); }

    /* The detail of an entry of the Cuaderno is wider and closer set (Decisiones, Revisiones). */
    .vv-side[data-look='entry'] { flex-basis: 340px; padding: 22px 16px 22px 20px; gap: 0; }
    .vv-side[data-look='entry'] header { flex: none; }
    .vv-side[data-look='entry'] h2 { margin-top: 2px; font-size: calc(16px * var(--vv-text-scale, 1)); line-height: calc(23px * var(--vv-text-scale, 1)); }
    .vv-side[data-look='entry'] .state { font-size: calc(12px * var(--vv-text-scale, 1)); }
    /* A result of the search: as wide, with more air around what it says (BuscarDetalle). */
    .vv-side[data-look='result'] { flex-basis: 340px; padding: 22px 20px; gap: 0; }
    .vv-side[data-look='result'] header { flex: none; }
    .vv-side[data-look='result'] h2 { font-size: 17px; line-height: 24px; }
    .state { display: inline-block; margin-top: 4px; font-size: 12px; color: var(--vv-ink-3); }
    .state[data-stressed] { color: var(--vv-ink); font-weight: 600; }
  `,
})
export class Side {
  readonly heading = input.required<string>();
  /** What it is, small over its name: its type, or what it sits in. */
  readonly over = input('');
  readonly label = input('');
  /** Whose it is, as initials in a circle before the name. */
  readonly initials = input('');
  /** The icon of its kind, before the name. */
  readonly icon = input('');
  /** Where it stands, under its name. */
  readonly state = input('');
  readonly stressed = input(false);
  readonly look = input<'view' | 'entry' | 'result'>('view');
  /** Whether it has its cross: a detail that is part of the page has none. */
  readonly closable = input(true);
  readonly closeLabel = input('');
  readonly closed = output<void>();
  /** ⌘↵ inside the detail. */
  readonly went = output<void>();
  protected readonly copy = es.views;
}
