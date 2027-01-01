import { ChangeDetectionStrategy, Component, DestroyRef, type OnInit, booleanAttribute, computed, inject, input } from '@angular/core';
import { Toast } from '../../shared/toast';
import { type Notice, Notices } from '../../state/base/notices.store';

/**
 * Draws the passing notice. The window has one, which stands where the column in sight says; what stands over the window as a
 * modal has its own with `here`. Only the one that came last draws it, so that it is never drawn twice.
 */
@Component({
  selector: 'vv-notices',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [Toast],
  template: `<vv-toast [of]="notice()" [text]="notice()?.text ?? null" [icon]="notice()?.icon ?? null" [action]="notice()?.action?.label ?? null"
    [second]="notice()?.second?.label ?? null" (acted)="notices.act('action')" (secondActed)="notices.act('second')" />`,
  styles: ':host { display: contents; }',
  host: {
    '[style.--vv-toast-start.px]': 'room()?.start',
    '[style.--vv-toast-end.px]': 'room()?.end',
    '[style.--vv-toast-inset.px]': 'room()?.over',
  },
})
export class NoticesHost implements OnInit {
  protected readonly notices = inject(Notices);
  private readonly destroyed = inject(DestroyRef);
  readonly here = input(false, { transform: booleanAttribute });
  protected readonly notice = computed((): Notice | null => (this.notices.nearest() === (this.here() ? this : null) ? this.notices.shown() : null));

  protected readonly room = computed(() => (this.here() ? null : this.notices.room()));

  ngOnInit(): void {
    if (this.here()) this.destroyed.onDestroy(this.notices.takeOver(this));
  }
}
