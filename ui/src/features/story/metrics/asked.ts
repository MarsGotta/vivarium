import { ChangeDetectionStrategy, Component, computed, inject, input, output, signal } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { discoveries } from '../../../copy/discoveries';
import { es, fill } from '../../../copy/es';
import type { MetricsBoard, Question, SharedName } from '../../../engine/bindings';
import { type PartWords, asideLabel, fewNote, questionText } from '../../../rules/story/metrics-board';
import type { EarlyName } from '../../../rules/story/discoveries';
import { type Notice, Notices } from '../../../state/base/notices.store';
import { FoundStore } from '../../../state/story/found.store';
import { MetricsStore } from '../../../state/story/metrics.store';
import { WorkStore } from '../../../state/writing/work.store';

/** What «La historia» asks her: the names two roots share and the questions the grid raises, to look at or to set aside. */
@Component({
  selector: 'vv-metrics-asked',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon],
  templateUrl: './asked.html',
  styleUrl: './asked.css',
})
export class MetricsAsked {
  readonly board = input.required<MetricsBoard>();
  readonly words = input.required<PartWords>();
  readonly sees = output<Question>();
  /** She wants the sentences of a shared name. */
  readonly shows = output<string>();
  private readonly store = inject(MetricsStore);
  private readonly notices = inject(Notices);
  /** The notice of what she set aside last. */
  private told: Notice | null = null;
  private readonly found = inject(FoundStore);
  private readonly work = inject(WorkStore);
  protected readonly copy = es.board;
  protected readonly failed = signal(false);
  protected readonly asked = computed(() => this.board().questions.map((question) => ({ question, ...questionText(question, this.board(), this.words()) })));
  /** What is named before the part that explains it, first: she can put it in order. */
  protected readonly early = this.found.early;
  protected readonly few = computed(() => fewNote(this.board().columns.length, this.words()));
  protected readonly asideText = computed(() => (this.board().setAside ? asideLabel(this.board().setAside) : null));

  constructor() {
    this.found.reload();
  }

  protected openEarly(line: EarlyName): void {
    void this.work.openBranch(line.part);
  }

  protected fineEarly(line: EarlyName): Promise<void> {
    return this.found.fine(line.look);
  }

  protected async fine(question: Question): Promise<void> {
    const kept = await this.store.setAside({ kind: 'question', key: question.key, fact: question.fact });
    this.failed.set(!kept);
    if (kept) this.told = this.notices.say({ text: this.copy.told, icon: 'check', action: { label: this.copy.undo, run: () => void this.takeBack(question.key) } });
  }

  /** Pressed from the notice, wherever she is by then: a refusal is said there, not in this column. */
  private async takeBack(key: string): Promise<void> {
    if (!(await this.store.setAside({ kind: 'showQuestion', key }))) this.notices.say({ text: discoveries.undoFailed });
  }

  protected async showAgain(): Promise<void> {
    this.notices.drop(this.told);
    this.failed.set(!await this.store.setAside({ kind: 'showQuestions' }));
  }

  protected async itIs(shared: SharedName, root: string): Promise<void> {
    this.failed.set(!await this.store.setAside({ kind: 'name', name: shared.key, root }));
  }

  protected sharedTitle(shared: SharedName): string {
    const how = shared.roots.length === 2 ? this.copy.two : this.copy.several;
    return fill(shared.people ? this.copy.sharedPeople : this.copy.sharedRoots, { name: shared.name, how });
  }

  protected sharedCount(shared: SharedName): string {
    const count = shared.mentions.length;
    return count === 1 ? this.copy.sharedOne : fill(this.copy.sharedMany, { count: String(count) });
  }

  protected seeShared(shared: SharedName): string {
    const count = shared.mentions.length;
    return count === 1 ? this.copy.seeOne : fill(this.copy.seeMany, { count: String(count) });
  }
}
