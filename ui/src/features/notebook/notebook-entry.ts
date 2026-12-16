import { ChangeDetectionStrategy, Component, computed, effect, inject, input, signal } from '@angular/core';
import { KiIcon, KiIconButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { NotebookEdit, NotebookEntry, RetiredPlace } from '../../engine/bindings';
import { type WorkPlaces, needsSearch, opensInWindow, placeName, pendingWhere } from '../../rules/notebook';
import { shortDay } from '../../rules/planned';
import { Engine } from '../../engine/engine.service';
import { NotebookStore } from '../../state/notebook.store';
import { WorkStore } from '../../state/work.store';
import { RootDecision } from '../roots';
import { NotebookDateField } from './notebook-date-field';
import { NotebookEntryActions } from './notebook-entry-actions';
import { NotebookDecisionFields } from './notebook-decision-fields';
import { NotebookNotices } from './notebook-notices';
import { NotebookPartField } from './notebook-part-field';
import { NotebookPhrases } from './notebook-phrases';
import { NotebookStanding } from './notebook-standing';
import { type PartChoice, gistOf, isDecision, isWatched, partsOf, titleOf } from './notebook-rules';

/**
 * One entry of the Cuaderno. Closed it is a row with its title, its day and its state; open it is the form
 * of its kind, and, for a decision or anything that retires phrases, where the replaced version is still told.
 */
@Component({
  selector: 'vv-notebook-entry',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiIconButton, NotebookDateField, NotebookEntryActions, NotebookStanding, NotebookDecisionFields, NotebookNotices, NotebookPartField, NotebookPhrases, RootDecision],
  templateUrl: './notebook-entry.html',
  styleUrl: './notebook-entry.css',
})
export class NotebookEntryCard {
  readonly entry = input.required<NotebookEntry>();
  readonly parts = input.required<readonly PartChoice[]>();
  protected readonly store = inject(NotebookStore);
  private readonly work = inject(WorkStore);
  private readonly engine = inject(Engine);
  protected readonly copy = es.notebook.entry;
  protected readonly standingCopy = es.notebook.standing;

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
  /** Where a decision stands: held in the text, still told the old way somewhere, or retired. */
  protected readonly standing = computed(() => (this.decision() ? this.store.standing(this.entry()) : null));
  protected readonly places = computed(() => (this.standing() === 'pending' ? this.store.placesOf(this.entry().id) : []));
  protected readonly pending = computed(() => this.standing() === 'pending');
  private readonly workPlaces = computed<WorkPlaces>(() => ({ nodes: this.work.work()?.nodes ?? [], documents: this.work.work()?.documents ?? [] }));
  protected readonly stateLabel = computed(() => {
    const standing = this.standing();
    if (standing) return this.standingCopy[standing];
    return this.entry().retired ? this.copy.retired : this.entry().state ? this.copy.decided : null;
  });
  /** The line that says where the old version is still told. */
  protected readonly pendingLine = computed(() => (this.pending() ? fill(this.standingCopy.pendingLine, { where: pendingWhere(this.places(), this.workPlaces()) }) : null));
  /** «13 dic · afecta a 8 (I)»: the day and the parts the decision affects, as PropCuaderno writes the meta line. */
  protected readonly summary = computed(() => {
    const entry = this.entry();
    const affected = partsOf(entry, this.places(), this.workPlaces());
    const affects = this.decision() && affected ? fill(this.standingCopy.affects, { parts: affected }) : affected;
    return [entry.date ? shortDay(entry.date) : null, affects].filter(Boolean).join(' · ');
  });
  /** «Ir a la frase · Ya no aplica» end the meta line of a decision that waits for the text. */
  protected readonly links = computed(() => this.pending() && !this.open());
  /** What the meta line says before its links: the summary, and the dot that leads to them when there are links. */
  protected readonly metaLead = computed(() => {
    const summary = this.summary();
    return this.links() && summary ? `${summary} · ` : summary;
  });
  /** Whether the first place that still tells the old version opens in the window; a file it cannot show goes to the Finder. */
  private readonly target = computed(() => this.places().find((place) => opensInWindow(place, this.workPlaces())) ?? this.places()[0] ?? null);
  private readonly firstOpens = computed(() => {
    const place = this.target();
    return !place || opensInWindow(place, this.workPlaces());
  });
  /** «Ir a la frase», or «Mostrar en el Finder» for a file the window cannot open, such as an episode's notes. */
  protected readonly goToText = computed(() => (this.firstOpens() ? this.standingCopy.goTo : this.standingCopy.reveal));
  protected readonly goToLabel = computed(() => fill(this.firstOpens() ? this.standingCopy.goToLabel : this.standingCopy.revealLabel, { title: this.entry().title }));
  protected readonly noLongerLabel = computed(() => fill(this.standingCopy.noLongerLabel, { title: this.entry().title }));
  protected readonly titleLine = computed(() => titleOf(this.entry()));
  /** The places the work's one search found for this entry, for the section under its form; none until the search has answered. */
  protected readonly found = computed(() => (!needsSearch(this.entry()) || this.store.searched() ? this.store.placesOf(this.entry().id) : null));
  protected readonly placeNamed = (place: RetiredPlace): string => placeName(place, this.workPlaces());
  protected readonly gist = computed(() => (this.open() ? null : gistOf(this.entry())));

  /** The author's changes against the entry as the engine holds it, and only those. */
  protected readonly edit = computed<NotebookEdit>(() => {
    const entry = this.entry();
    const changed = (now: string, was: string | null): string | null => (now.trim() !== (was ?? '') ? now : null);
    const phrases = this.phrases();
    const same = phrases.length === entry.phrases.length && phrases.every((phrase, at) => phrase === entry.phrases[at]);
    return {
      title: changed(this.title(), titleOf(entry)),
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
    // The heading is the title the list shows, whole; it only becomes the file's title when the author changes it.
    this.title.set(titleOf(entry));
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

  /** «Ir a la frase»: the first place of the work that still tells the old version, at its sentence; or that file in the Finder. */
  protected async goToSentence(): Promise<void> {
    const place = this.target();
    if (!place) return;
    if (!this.firstOpens()) return this.reveal(place);
    if (place.kind === 'root') return void this.work.openMentionRoot(place.id);
    if (place.kind === 'entry') return void this.work.openNotebook(place.id);
    const hit = place.hits[0];
    await (hit === undefined ? this.work.openBranch(place.id) : this.work.openBranchAt(place.id, hit.block, hit.quote));
  }

  /** A file the window cannot show is shown in the Finder: the engine finds it in the tree, no path is built here. */
  private async reveal(place: RetiredPlace): Promise<void> {
    const workId = this.work.work()?.id;
    if (!workId) return;
    const target = place.kind === 'branch' ? { kind: 'branch' as const, workId, branchId: place.id } : { kind: 'work' as const, workId };
    await this.engine.revealInFinder(target).catch(() => undefined);
  }

  /** «Ya no aplica»: the decision is retired, so the work is no longer searched for what it replaced. */
  protected async retire(): Promise<void> {
    const none = { title: null, date: null, about: null, decidedBy: null, decision: null, replaces: null, phrases: null, text: null };
    await this.store.save(this.entry(), { ...none, state: 'retirada' });
  }

  protected openPart(): void {
    const about = this.entry().about;
    if (about) void this.work.openBranch(about);
  }

  protected read(event: Event): string {
    return (event.currentTarget as HTMLInputElement).value;
  }
}
