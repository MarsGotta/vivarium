import { ChangeDetectionStrategy, Component, computed, input, linkedSignal, output } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { Delivery, Gender } from '../../engine/bindings';
import { dayNear, standing } from '../../rules/deliveries';
import { ActionButton } from '../../shared/action-button';
import { Markdown } from '../../shared/markdown';
import { DeliveryPast } from './delivery-past';
import { DeliveryPublished } from './delivery-published';
import { DeliverySteps } from './delivery-steps';
import { DeliveryWhen } from './delivery-when';

/** What the author does to the part whose detail is open. */
export type DetailAct =
  | { readonly kind: 'moving'; readonly on: boolean }
  | { readonly kind: 'day'; readonly day: string | null }
  | { readonly kind: 'approve' }
  | { readonly kind: 'publish'; readonly link: string | null }
  | { readonly kind: 'open' }
  | { readonly kind: 'changes' };

/** The inside of a part's detail at the right of Entregas: what it is about, when it goes out and where it stands. */
@Component({
  selector: 'vv-delivery-detail',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [ActionButton, DeliveryPast, DeliveryPublished, DeliverySteps, DeliveryWhen, KiButton, Markdown],
  templateUrl: './delivery-detail.html',
  styleUrl: './delivery-detail.css',
})
export class DeliveryDetail {
  readonly part = input.required<Delivery>();
  readonly summary = input('');
  readonly openLabel = input.required<string>();
  readonly gender = input.required<Gender>();
  readonly today = input.required<string>();
  readonly moving = input(false);
  readonly busy = input(false);
  /** Which days already hold a part, to say which of the ones suggested are free. */
  readonly taken = input<ReadonlySet<string>>(new Set<string>());
  readonly copying = input.required<() => Promise<string | null>>();
  readonly acted = output<DetailAct>();

  protected readonly copy = es.calendar;
  /** The copy of the part's detail starts over with another part. */
  protected readonly publishing = linkedSignal({ source: () => this.part().branchId, computation: () => false });
  protected readonly copied = linkedSignal({ source: () => this.part().branchId, computation: () => false });
  protected readonly standing = computed(() => standing(this.part()));
  protected readonly out = computed(() => this.standing() === 'published');
  protected readonly approved = computed(() => this.standing() === 'approved');
  protected readonly past = computed(() => {
    const date = this.part().date;
    return !this.out() && date !== null && date < this.today();
  });
  protected readonly pastLine = computed(() => {
    const date = this.part().date ?? '';
    const yesterday = new Date(`${this.today()}T00:00:00Z`).getTime() - new Date(`${date}T00:00:00Z`).getTime() === 86_400_000;
    return yesterday
      ? fill(this.copy.past, { name: this.part().short })
      : fill(this.copy.pastDay, { name: this.part().short, day: dayNear(date, this.today()) });
  });
  protected readonly words = computed(() => {
    const male = this.gender() === 'masculine';
    const copy = this.copy;
    return {
      moving: male ? copy.movingMasculine : copy.moving,
      approve: male ? copy.approveMasculine : copy.approve,
      toToday: male ? copy.toTodayMasculine : copy.toToday,
      alreadyOut: male ? copy.alreadyOutMasculine : copy.alreadyOut,
    };
  });
  protected readonly offerOut = computed(() => this.copied() && !this.publishing());
  protected readonly droppable = computed(() => !this.out() && this.part().date !== null);
  protected readonly approveWords = computed(() => (this.part().reopened ? this.copy.again : this.words().approve));

  protected readonly run = async (): Promise<string | null> => {
    const failed = await this.copying()();
    if (failed === null) this.copied.set(true);
    return failed;
  };

  protected publish(link: string): void {
    this.publishing.set(false);
    this.acted.emit({ kind: 'publish', link: link.trim() || null });
  }
}
