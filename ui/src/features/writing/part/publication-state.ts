import { ChangeDetectionStrategy, Component, DestroyRef, computed, inject, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { agree, es, fill } from '../../../copy/es';
import { isIsoDate, longDate } from '../../../rules/dates';
import { lowerFirst } from '../../../rules/phrases';
import { ApprovalStore } from '../../../state/publishing/approval.store';
import { ShellActions } from '../../../state/shell/shell-actions';
import { PublicationStore } from '../../../state/publishing/publication.store';
import { EditorSessionStore } from '../../../state/writing/editor-session.store';
import { Waits } from '../../../shared/waits';
import { DateField } from '../../../shared/date-field';
import { FieldPopover, FieldState } from '../../../shared/field-popover';

/**
 * What changes the state of the open part once it is approved: it is given a day, keeps it, loses it or goes back to draft.
 * Published is reached only by marking it published, and a draft is approved without a popover (P23). The state is the badge
 * of the part's header; this opens from «⋯» («Poner fecha…», «Cambiar la fecha…») and hangs from that badge. The state lives
 * in the part's own front matter; this only asks the engine to change it.
 */
@Component({
  selector: 'vv-publication-state',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [DateField, FieldPopover, KiButton, Waits],
  templateUrl: './publication-state.html',
  styleUrl: './publication-state.css',
})
export class PublicationState {
  private readonly publication = inject(PublicationStore);
  private readonly session = inject(EditorSessionStore);
  private readonly approval = inject(ApprovalStore);
  protected readonly copy = es.control;
  protected readonly state = new FieldState(() => this.session.current()?.id);
  protected readonly text = signal('');
  protected readonly status = computed(() => this.session.current()?.status ?? null);
  /** Published parts keep their state, and a draft has nothing to choose: the popover is for approved parts, with a day or without. */
  protected readonly available = computed(() => this.status() === 'approved' || this.status() === 'scheduled');
  protected readonly dialog = computed(() => {
    const level = this.session.current()?.level;
    return level ? fill(this.copy.dialog, { article: lowerFirst(agree(es.outside.article, level.gender)), noun: level.noun }) : '';
  });
  protected readonly body = computed(() => {
    const status = this.status();
    if (status === 'scheduled') {
      const day = this.session.current()?.planned;
      return fill(this.copy.scheduledBody, { date: day ? longDate(day) : '' });
    }
    return this.copy.approvedBody;
  });
  protected readonly valid = computed(() => isIsoDate(this.text()));

  constructor() {
    const released = inject(ShellActions).register('state', () => this.change(), () => this.status() === 'draft' || this.available());
    inject(DestroyRef).onDestroy(released);
  }

  /** A draft is approved at once, or read first; an approved part opens its popover. */
  private change(): void {
    if (this.status() === 'draft') void this.approval.approve();
    else this.toggle();
  }

  private toggle(): void {
    if (this.state.open()) {
      this.state.close();
      return;
    }
    this.text.set(this.session.current()?.planned ?? '');
    this.state.show();
  }

  protected async schedule(): Promise<void> {
    if (this.valid()) await this.write({ kind: 'scheduled', day: this.text() });
  }

  protected unschedule(): Promise<void> {
    return this.write({ kind: 'approved' }, true);
  }

  protected draft(): Promise<void> {
    return this.write({ kind: 'draft' });
  }

  private async write(change: Parameters<PublicationStore['setPublicationState']>[0], clearDay = false): Promise<void> {
    await this.state.write(async () => {
      if (clearDay && !await this.publication.setPlanned(null)) return false;
      return this.publication.setPublicationState(change);
    });
  }
}
