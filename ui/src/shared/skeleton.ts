import { NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { SKELETONS, type BonePiece, type SkeletonShape, isGroup } from '../rules/skeletons';

/** The gap a screen shows while what it holds is on its way, with the shape of what comes (CargaPantallas). It breathes slowly, and stays still with reduced motion. */
@Component({
  selector: 'vv-skeleton',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [NgTemplateOutlet],
  template: `
    <ng-container *ngTemplateOutlet="laidOut; context: { $implicit: bones() }" />
    <ng-template #laidOut let-of>
      @for (piece of pieces(of); track $index) {
        @if (group(piece); as laid) {
          <div [class]="laid.lay" [class.grow]="laid.grow" [class.centre]="laid.centre" [class.end]="laid.end" [style.gap.px]="laid.gap" [style.margin-top.px]="laid.top">
            <ng-container *ngTemplateOutlet="laidOut; context: { $implicit: laid.of }" />
          </div>
        } @else if (bone(piece); as gap) {
          <span class="vv-sk" [class.placed]="gap.at" [attr.data-t]="gap.kind" [style.width]="gap.width" [style.height.px]="gap.height" [style.border-radius.px]="gap.radius"
            [style.margin-top.px]="gap.top" [style.left]="gap.at?.left" [style.top]="gap.at?.top"></span>
        }
      }
    </ng-template>
  `,
  styles: `
    :host { display: block; }
    .row { display: flex; align-items: center; }
    .row > .vv-sk { flex: 0 1 auto; }
    .column, .card, .days { display: flex; flex-direction: column; min-width: 0; }
    .card { padding: 20px; border: 1px solid var(--vv-line); border-radius: 12px; }
    .days { flex: 1 1 0; min-height: 98px; box-sizing: border-box; padding: 6px; border: 1px solid var(--vv-line); border-radius: 10px; background: var(--vv-raised); }
    .grow { flex: 1 1 0; }
    .centre { justify-content: space-evenly; }
    .end { justify-content: flex-end; }
    .vv-sk { max-width: 100%; }
    .placed { position: absolute; }
  `,
  host: { 'aria-hidden': 'true' },
})
export class Skeleton {
  readonly shape = input.required<SkeletonShape>();
  protected readonly bones = computed<readonly BonePiece[]>(() => SKELETONS[this.shape()]);
  /** What the template hands on to itself, which a template cannot type. */
  protected readonly pieces = (of: unknown) => of as readonly BonePiece[];
  protected readonly group = (piece: BonePiece) => (isGroup(piece) ? piece : null);
  protected readonly bone = (piece: BonePiece) => (isGroup(piece) ? null : piece);
}
