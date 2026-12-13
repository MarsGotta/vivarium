import { ChangeDetectionStrategy, Component, computed, effect, inject, input, signal } from '@angular/core';
import { KiBadge, KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import type { NotebookEdit, NotebookEntry } from '../../engine/bindings';
import { NotebookStore } from '../../state/notebook.store';
import { WorkStore } from '../../state/work.store';
import { RootDecision } from '../roots';
import { NotebookDecisionFields } from './notebook-decision-fields';
import { NotebookNotices } from './notebook-notices';
import { NotebookPartField } from './notebook-part-field';
import { NotebookPhrases } from './notebook-phrases';
import { type PartChoice, gistOf, isDecision, isWatched } from './notebook-rules';

/**
 * One entry of the Cuaderno. Closed it is a row with its title, its day and its state; open it is the form
 * of its kind, and, for a decision or anything that retires phrases, where the replaced version is still told.
 */
@Component({
  selector: 'vv-notebook-entry',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBadge, KiButton, NotebookDecisionFields, NotebookNotices, NotebookPartField, NotebookPhrases, RootDecision],
  templateUrl: './notebook-entry.html',
  styleUrl: './notebook-entry.css',
})
export class NotebookEntryCard {
  readonly entry = input.required<NotebookEntry>();
  readonly parts = input.required<readonly PartChoice[]>();
  protected readonly store = inject(NotebookStore);
  private readonly work = inject(WorkStore);
  protected readonly copy = es.notebook.entry;

  protected readonly open = computed(() => this.store.selected() === this.entry().id);
  protected readonly decision = computed(() => isDecision(this.entry()));
  protected readonly watched = computed(() => isWatched(this.entry()));

  protected readonly title = signal('');
  protected readonly date = signal('');
  protected readonly now = signal('');
  protected readonly replaces = signal('');
  protected readonly decidedBy = signal('');
  protected readonly state = signal('');
  protected readonly text = signal('');
  protected readonly about = signal('');
  protected readonly phrases = signal<readonly string[]>([]);
  private readonly saved = signal(false);

  protected readonly part = computed(() => this.parts().find((part) => part.id === this.entry().about) ?? null);
  protected readonly textLabel = computed(() => {
    const kind = this.entry().kind;
    return kind === 'revision' ? this.copy.textRevision : kind === 'decision' ? this.copy.text : this.copy.textKnowledge;
  });
  protected readonly stateLabel = computed(() => (this.entry().retired ? this.copy.retired : this.entry().state ? this.copy.decided : null));
  protected readonly summary = computed(() => [this.entry().date, this.part()?.label ?? this.entry().aboutName, this.entry().origin ? this.copy.origin : null].filter(Boolean).join(' · '));
  protected readonly gist = computed(() => (this.open() ? null : gistOf(this.entry())));

  /** The author's changes against the entry as the engine holds it, and only those. */
  protected readonly edit = computed<NotebookEdit>(() => {
    const entry = this.entry();
    const changed = (now: string, was: string | null): string | null => (now.trim() !== (was ?? '') ? now : null);
    const phrases = this.phrases();
    const same = phrases.length === entry.phrases.length && phrases.every((phrase, at) => phrase === entry.phrases[at]);
    return {
      title: changed(this.title(), entry.title),
      date: changed(this.date(), entry.date),
      about: changed(this.about(), entry.about),
      decidedBy: changed(this.decidedBy(), entry.decidedBy),
      decision: changed(this.now(), entry.decision),
      replaces: changed(this.replaces(), entry.replaces),
      state: changed(this.state(), entry.state),
      phrases: same ? null : [...phrases],
      text: changed(this.text(), entry.text),
    };
  });
  protected readonly dirty = computed(() => Object.values(this.edit()).some((value) => value !== null));
  protected readonly showSaved = computed(() => this.saved() && !this.dirty());

  constructor() {
    // The form starts again from the entry whenever the engine hands over a new one.
    effect(() => this.reset(this.entry()));
  }

  private reset(entry: NotebookEntry): void {
    this.title.set(entry.title);
    this.date.set(entry.date ?? '');
    this.now.set(entry.decision ?? '');
    this.replaces.set(entry.replaces ?? '');
    this.decidedBy.set(entry.decidedBy ?? '');
    this.state.set(entry.state ?? '');
    this.text.set(entry.text);
    this.about.set(entry.about ?? '');
    this.phrases.set(entry.phrases);
  }

  protected toggle(): void {
    this.saved.set(false);
    this.store.open(this.entry().id);
  }

  protected async save(): Promise<void> {
    this.saved.set(await this.store.save(this.entry(), this.edit()) !== null);
  }

  protected discard(): void {
    this.reset(this.entry());
    this.store.reload();
  }

  protected openPart(): void {
    const about = this.entry().about;
    if (about) void this.work.openBranch(about);
  }

  protected read(event: Event): string {
    return (event.currentTarget as HTMLInputElement).value;
  }
}
