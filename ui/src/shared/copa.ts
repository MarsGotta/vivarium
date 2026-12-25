import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { type CopaState, copaPieces, copaTrunk, isFullMark, pieceDelay } from '../rules/copa';

/** The data-st marks of `.vv-copa` in vivarium.css. */
const STYLE_STATE: Partial<Record<CopaState, string>> = { working: 'ia', off: 'sin' };

/**
 * The mark «Copa»: a paragraph that is the crown of a tree. Without a `label` it is decoration and hidden from assistive technology.
 * `tile` draws it as the app's icon, on its own ground.
 */
@Component({
  selector: 'vv-copa',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <svg class="vv-copa" viewBox="0 0 100 100" [attr.width]="size()" [attr.height]="size()" [attr.data-st]="styleState()"
      [class.full]="full()" [class.tile]="tile()" [class.opening]="state() === 'opening'"
      [attr.role]="label() ? 'img' : null" [attr.aria-label]="label()" [attr.aria-hidden]="label() ? null : 'true'">
      @if (tile()) { <rect class="ground" x="0.7" y="0.7" width="98.6" height="98.6" rx="22.4" /> }
      <g [attr.transform]="tile() ? 'translate(15 15) scale(0.7)' : null">
        @for (piece of pieces(); track $index) {
          <rect class="r" [class]="'r' + ($index + 1)" [class.p]="piece.light" [attr.x]="piece.x" [attr.y]="piece.y"
            [attr.width]="piece.width" [attr.height]="piece.height" [attr.rx]="piece.height / 2" [style.animation-delay.ms]="delay($index)" />
        }
        <rect [attr.x]="trunk().x" [attr.y]="trunk().y" [attr.width]="trunk().width" [attr.height]="trunk().height" [attr.rx]="trunk().width / 2" />
      </g>
      @if (state() === 'attention') { <circle class="dot" cx="92" cy="87.5" r="12.5" /> }
    </svg>
  `,
  styles: `
    :host { display: inline-flex; flex: none; }
    svg { overflow: visible; }
    .dot { fill: var(--vv-warn); stroke: var(--vv-paper); stroke-width: 4.5; }
    .tile .ground { fill: var(--vv-logo-suelo); stroke: var(--vv-logo-filo); stroke-width: 1.4; }
    .tile rect { fill: var(--vv-logo-copa); }
    .tile .p { fill: var(--vv-logo-palabra); }
    .full[data-st='sin'] .p { stroke: var(--vv-ink-4); stroke-width: 3.4; stroke-linejoin: round; }
    .full[data-st='ia'] .r { animation: vv-copa-word 1.8s linear infinite; }
    @keyframes vv-copa-word { 0%, 12.5% { fill: var(--vv-copa-ia); } 18%, 100% { fill: var(--vv-copa-a); } }
    .opening .r { animation: vv-copa-open 100ms ease-out both; }
    @keyframes vv-copa-open { from { opacity: 0; } to { opacity: 1; } }
    @media (prefers-reduced-motion: reduce) {
      .full[data-st='ia'] .r, .opening .r { animation: none; }
    }
  `,
})
export class Copa {
  readonly size = input.required<number>();
  readonly state = input<CopaState>('rest');
  readonly label = input<string>();
  readonly tile = input(false, { transform: (value: boolean | '') => value !== false });
  protected readonly full = computed(() => isFullMark(this.size()));
  protected readonly pieces = computed(() => copaPieces(this.size(), this.state()));
  protected readonly trunk = computed(() => copaTrunk(this.size()));
  protected readonly styleState = computed(() => STYLE_STATE[this.state()] ?? null);

  protected delay(index: number): number | null {
    return pieceDelay(this.size(), this.state(), index);
  }
}
