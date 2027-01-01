import { ChangeDetectionStrategy, Component, computed, inject, input, output, signal } from '@angular/core';
import { es, fill } from '../../../copy/es';
import type { BoardPart, BoardRow, MetricsBoard } from '../../../engine/bindings';
import { plannedDay } from '../../../rules/publishing/planned';
import { Notices } from '../../../state/base/notices.store';
import { NotebookStore } from '../../../state/notebook/notebook.store';
import { MetricsStore } from '../../../state/story/metrics.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';

/** How many parts ahead are offered. */
const AHEAD = 4;

/** «Decidir dónde vuelve»: she picks a part still to be written, and it is noted as a decision of the notebook about that part. */
@Component({
  selector: 'vv-metrics-decide',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <div class="vv-ar-l">
      @for (part of parts(); track part.id) {
        <button type="button" class="vv-ar-i" [disabled]="busy()" (click)="back(part)">
          <span>{{ part.name }}</span><small>{{ day(part) }}</small>
        </button>
      }
      <button type="button" class="vv-ar-i" [disabled]="busy()" (click)="never()">
        <span>{{ copy.comesBack }}</span><small>{{ copy.asDecision }}</small>
      </button>
      <button type="button" class="vv-ar-i" (click)="done.emit()"><span>{{ copy.dontKnow }}</span></button>
    </div>
    @if (failed()) { <p role="alert">{{ copy.failed }}</p> }
  `,
  styles: `
    .vv-ar-l { margin: 0 -8px; padding: 0; }
    .vv-ar-i { min-height: 40px; cursor: pointer; }
    .vv-ar-i:hover { background: var(--vv-panel-3); }
  `,
})
export class MetricsDecide {
  readonly board = input.required<MetricsBoard>();
  readonly row = input.required<BoardRow>();
  readonly done = output<void>();
  private readonly notebook = inject(NotebookStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly store = inject(MetricsStore);
  private readonly notices = inject(Notices);
  protected readonly copy = es.board;
  protected readonly busy = signal(false);
  protected readonly failed = signal(false);
  protected readonly parts = computed(() => this.board().unwritten.slice(0, AHEAD));

  protected day(part: BoardPart): string {
    return part.planned ? plannedDay(part.planned) : this.copy.noDate;
  }

  protected async back(part: BoardPart): Promise<void> {
    await this.note(fill(this.copy.noteBack, { name: this.row().name, place: part.place }), part.id);
  }

  /** She will not bring it back: it is noted, and the question about it is set aside. */
  protected async never(): Promise<void> {
    const noted = await this.note(fill(this.copy.noteGone, { name: this.row().name }), null);
    if (!noted) return;
    const asked = this.board().questions.find((question) => question.kind !== 'apart' && question.roots[0]?.id === this.row().id);
    if (asked) await this.store.setAside({ kind: 'question', key: asked.key, fact: asked.fact });
  }

  private async note(title: string, about: string | null): Promise<boolean> {
    const work = this.openWork.id();
    if (!work || this.busy()) return false;
    this.busy.set(true);
    const noted = await this.notebook.noteDecision(work, title, about);
    this.busy.set(false);
    this.failed.set(!noted);
    if (!noted) return false;
    this.notices.say({ text: title, icon: 'check' });
    this.done.emit();
    return true;
  }
}
