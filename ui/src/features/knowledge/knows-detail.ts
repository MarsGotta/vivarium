import { ChangeDetectionStrategy, Component, computed, inject, input, output, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { KnowsMoment, KnowsState } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { initials } from '../../rules/who-knows';
import { WorkStore } from '../../state/work.store';
import { Side } from '../../shared/side';
import { Toast } from '../../shared/toast';
import type { Chosen } from './chosen';

const STATES: readonly KnowsState[] = ['unaware', 'suspects', 'knows'];

/** One cross at the right: since when, the sentence it comes from, what she says now and the way to the secret. */
@Component({
  selector: 'vv-knows-detail',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, Side, Toast],
  templateUrl: './knows-detail.html',
  styleUrl: './knows-detail.css',
})
export class KnowsDetail {
  readonly workId = input.required<string>();
  readonly chosen = input.required<Chosen>();
  readonly moment = input.required<string>();
  readonly moments = input.required<readonly KnowsMoment[]>();
  readonly changed = output<void>();
  readonly closed = output<void>();
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  protected readonly copy = es.whoKnows;
  protected readonly states = STATES;
  private readonly busy = signal(false);
  /** What the notice says, and the change it takes back. */
  protected readonly notice = signal<{ text: string; id: string | null } | null>(null);

  protected readonly cell = computed(() => this.chosen().cell);
  protected readonly heading = computed(() => fill(this.copy.detail, { name: this.chosen().person.name.split(' ')[0] ?? '', secret: this.chosen().secret.name }));
  protected readonly initials = computed(() => initials(this.chosen().person.name));
  protected readonly mark = computed(() => ({ knows: 'si', suspects: 'medio', unaware: 'no' })[this.cell().state]);
  protected readonly state = computed(() => {
    const { state, since } = this.cell();
    const word = this.copy[state];
    return state === 'unaware' ? word : fill(this.copy.since, { state: word, since: since ?? this.copy.always });
  });
  protected readonly draftNote = computed(() => {
    const gender = this.work.work()?.types.find((type) => type.publishable)?.gender ?? 'feminine';
    return this.copy.draftNote[gender];
  });
  protected readonly goTo = computed(() => fill(this.copy.goTo, { label: this.cell().since ?? '' }));
  protected readonly later = computed(() => {
    const later = this.cell().later;
    if (!later) return '';
    return fill(later.suspects ? this.copy.laterSuspects : this.copy.laterKnows, { name: this.chosen().person.name.split(' ')[0] ?? '', label: later.label });
  });

  protected go(): void {
    const part = this.cell().sinceId;
    if (part) void this.work.openBranch(part);
  }

  protected openSecret(): void {
    void this.work.openMentionRoot(this.chosen().secret.id);
  }

  protected async say(state: KnowsState): Promise<void> {
    if (this.busy() || state === this.cell().state || !this.moment()) return;
    this.busy.set(true);
    const { secret, person } = this.chosen();
    try {
      const done = await this.engine.setKnows(this.workId(), { secret: secret.id, who: person.id, moment: this.moment() }, state);
      if (done?.kind === 'added') this.notice.set({ text: fill(this.copy.changed, { name: secret.name }), id: done.id });
      this.changed.emit();
    } catch {
      this.notice.set({ text: this.copy.changeFailed, id: null });
    } finally {
      this.busy.set(false);
    }
  }

  protected async undo(): Promise<void> {
    const id = this.notice()?.id;
    if (!id) return;
    this.notice.set(null);
    try {
      await this.engine.undoAddition(this.workId(), id);
      this.changed.emit();
    } catch {
      this.notice.set({ text: this.copy.undoFailed, id: null });
    }
  }
}
