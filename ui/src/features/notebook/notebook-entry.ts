import { ChangeDetectionStrategy, Component, ElementRef, Injector, afterNextRender, computed, effect, inject, input, signal, untracked } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { EntryTitle } from './entry-title';
import type { EntryMedia, NotebookEdit, NotebookEntry, RetiredPlace } from '../../engine/bindings';
import { type WorkPlaces, needsSearch, opensInWindow, pageOfEntry, placeName, pendingWhere } from '../../rules/notebook/notebook';
import { shortDay } from '../../rules/dates';
import { Engine } from '../../engine/engine.service';
import { chooseFiles, nameOf, refusalLine, sayQuietly } from '../../editor/media-files';
import { kindOfName } from '../../engine/media';
import { heldForm } from '../../state/library/held-forms';
import { NotebookStore } from '../../state/notebook/notebook.store';
import { WorkStore } from '../../state/writing/work.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';
import { RootDecision } from '../roots';
import { NotebookDateField } from './notebook-date-field';
import { NotebookEntryActions } from './notebook-entry-actions';
import { NotebookDecisionFields } from './notebook-decision-fields';
import { type EntryForm, editOf, followEntry, saysMore, valuesOf } from './notebook-form';
import { NotebookMedia } from './notebook-media';
import { NotebookNoteOut } from './notebook-note-out';
import { NotebookNotices } from './notebook-notices';
import { NotebookPartField } from './notebook-part-field';
import { NotebookPhrases } from './notebook-phrases';
import { NotebookStanding } from './notebook-standing';
import { type PartChoice, gistOf, isDecision, isWatched, partsOf, titleOf } from '../../rules/notebook/entries';
import { bytesOf } from '../../engine/media-bytes';

/**
 * One entry of the Cuaderno. Closed it is a row with its title, its day and its state; open it is the form
 * of its kind, and, for a decision or anything that retires phrases, where the replaced version is still told.
 */
@Component({
  selector: 'vv-notebook-entry',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [EntryTitle, KiButton, KiIcon, KiIconButton, NotebookNoteOut, NotebookDateField, NotebookMedia, NotebookEntryActions, NotebookStanding, NotebookDecisionFields, NotebookNotices, NotebookPartField, NotebookPhrases, RootDecision],
  templateUrl: './notebook-entry.html',
  styleUrl: './notebook-entry.css',
})
export class NotebookEntryCard {
  readonly entry = input.required<NotebookEntry>();
  readonly parts = input.required<readonly PartChoice[]>();
  protected readonly store = inject(NotebookStore);
  private readonly work = inject(WorkStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly engine = inject(Engine);
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef);
  private readonly injector = inject(Injector);
  protected readonly copy = es.notebook.entry;
  protected readonly standingCopy = es.notebook.standing;
  protected readonly mediaCopy = es.media;
  protected readonly workId = computed(() => this.openWork.id() ?? null);

  protected readonly open = computed(() => this.store.selected() === this.entry().id);
  protected readonly decision = computed(() => isDecision(this.entry()));
  protected readonly watched = computed(() => isWatched(this.entry()));
  /** Whether it can tell a replaced version: a loose note replaces nothing. */
  protected readonly retires = computed(() => this.entry().kind !== 'note' || this.entry().phrases.length > 0);

  /** In the narrow column at the right the title wraps, so that all of it is read while it is changed. */
  readonly wraps = input(false);
  protected readonly title = signal('');
  protected readonly date = signal('');
  protected readonly now = signal('');
  protected readonly replaces = signal('');
  protected readonly decidedBy = signal('');
  protected readonly state = signal('');
  protected readonly text = signal('');
  /** The entry's pictures, sounds and films: not part of the text box, which holds the prose only. */
  protected readonly media = signal<readonly EntryMedia[]>([]);
  protected readonly about = signal('');
  protected readonly phrases = signal<readonly string[]>([]);
  private readonly saved = signal(false);

  protected readonly textLabel = computed(() => {
    const kind = this.entry().kind;
    if (kind === 'revision') return this.copy.textRevision;
    return kind === 'decision' || kind === 'note' ? this.copy.text : this.copy.textKnowledge;
  });
  /** Where a decision stands: held in the text, still told the old way somewhere, or retired. */
  protected readonly standing = computed(() => (this.decision() ? this.store.standing(this.entry()) : null));
  protected readonly places = computed(() => (this.standing() === 'pending' ? this.store.placesOf(this.entry().id) : []));
  protected readonly pending = computed(() => this.standing() === 'pending');
  private readonly workPlaces = computed<WorkPlaces>(() => ({ nodes: this.openWork.work()?.nodes ?? [], documents: this.openWork.work()?.documents ?? [] }));
  protected readonly stateLabel = computed(() => {
    const standing = this.standing();
    if (standing) return this.standingCopy[standing];
    return this.entry().retired ? this.copy.retired : this.entry().state ? this.copy.decided : null;
  });
  /** The line that says where the old version is still told. */
  protected readonly pendingLine = computed(() => (this.pending() ? fill(this.standingCopy.pendingLine, { where: pendingWhere(this.places(), this.workPlaces()) }) : null));
  /** «13 dic · afecta a 8 (I)»: the day and the parts the decision affects, as Cuaderno writes the meta line. */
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

  /** The entry her changes are over: the one the file held when she began, until it is read again. */
  private readonly over = signal<NotebookEntry | null>(null);
  /** Her form, kept when the page of the Cuaderno is taken away. */
  protected readonly held = heldForm<EntryForm | null>(() => `entry/${this.heldAt().key}`, () => this.heldAt().place, null);
  protected readonly heldAt = computed(() => {
    const [work, { id, ...entry }] = [this.workId() ?? '', this.entry()];
    // The way back names the page of its kind, so that it opens on the form and not only to be read.
    const show = () => this.work.openRequested(work, { form: () => this.work.openNotebook(id, pageOfEntry(id)) });
    return { key: `${work}/${id}`, place: { name: fill(es.unsaved.where.entry, { title: titleOf(entry) }), show } };
  });
  private readonly form = computed<EntryForm>(() => ({
    over: this.over() ?? this.entry(),
    values: {
      title: this.title(), date: this.date(), now: this.now(), replaces: this.replaces(), decidedBy: this.decidedBy(), state: this.state(),
      text: this.text(), media: this.media(), about: this.about(), phrases: this.phrases(),
    },
  }));
  /** The author's changes, and only those. */
  protected readonly edit = computed<NotebookEdit>(() => editOf(this.form()));
  protected readonly dirty = computed(() => saysMore(this.form()));
  protected readonly showSaved = computed(() => this.saved() && !this.dirty());

  constructor() {
    // The engine hands over the entry again whenever the Cuaderno is read: what she has typed stays in the form.
    effect(() => {
      const entry = this.entry();
      untracked(() => this.fill(followEntry(this.over() ? this.form() : this.held() ?? { over: entry, values: valuesOf(entry) }, entry)));
    });
    effect(() => {
      const form = this.form();
      untracked(() => this.over() && this.keep(form));
    });
  }

  /** Holds the form while it has something of hers to save. */
  private keep(form: EntryForm): void {
    if (saysMore(form)) this.held.set(form);
    else this.held.drop();
  }

  private fill({ over, values }: EntryForm): void {
    this.over.set(over);
    this.title.set(values.title);
    this.date.set(values.date);
    this.now.set(values.now);
    this.replaces.set(values.replaces);
    this.decidedBy.set(values.decidedBy);
    this.state.set(values.state);
    this.text.set(values.text);
    this.media.set(values.media);
    this.about.set(values.about);
    this.phrases.set(values.phrases);
  }

  /** Saved or let go: what is held changes at once, since the page is read again and draws the entry anew. */
  private settle(form: EntryForm): void {
    this.fill(form);
    this.keep(form);
  }

  /** Opens or closes the entry; the keyboard stays with it: on its title field once open, on its heading button once closed. */
  protected toggle(): void {
    const opening = !this.open();
    this.saved.set(false);
    this.store.open(this.entry().id);
    afterNextRender(() => this.host.nativeElement.querySelector<HTMLElement>(opening ? '.entry-title-field' : '.entry-open')?.focus(), { injector: this.injector });
  }

  /** Saves her changes. What she typed while they were being saved is still to be saved, over the entry as it is now. */
  protected async save(): Promise<void> {
    const sent = this.form();
    const saved = await this.store.save(sent.over, this.edit());
    if (saved) this.settle(followEntry(this.form(), saved, sent.values));
    this.saved.set(saved !== null);
  }

  /** The note was taken out: what was typed in it goes with it. */
  protected gone(): void {
    this.held.drop();
    this.store.open(null);
    this.store.reload();
  }

  protected discard(): void {
    this.settle({ over: this.entry(), values: valuesOf(this.entry()) });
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
    const workId = this.openWork.id();
    if (!workId) return;
    const target = place.kind === 'branch' ? { kind: 'branch' as const, workId, branchId: place.id } : { kind: 'work' as const, workId };
    await this.engine.revealInFinder(target).catch(() => undefined);
  }

  /** «Ya no aplica»: the decision is retired, so the work is no longer searched for what it replaced. */
  protected async retire(): Promise<void> {
    const none = { title: null, date: null, about: null, decidedBy: null, decision: null, replaces: null, phrases: null, text: null, media: null };
    await this.store.save(this.entry(), { ...none, state: 'retirada' });
  }

  protected openPart(): void {
    const about = this.entry().about;
    if (about) void this.work.openBranch(about);
  }

  /** The picker of «Añadir imagen o archivo». */
  protected choose(): void {
    chooseFiles((files) => void this.addFiles(files));
  }

  protected pasted(event: ClipboardEvent): void {
    const files = [...(event.clipboardData?.files ?? [])];
    // Copied text that carries a picture of itself too pastes as text.
    if (files.length === 0 || (event.clipboardData?.getData('text/plain') ?? '').trim() !== '') return;
    event.preventDefault();
    void this.addFiles(files);
  }

  protected dragged(event: DragEvent): void {
    if (event.dataTransfer?.types.includes('Files')) event.preventDefault();
  }

  protected dropped(event: DragEvent): void {
    const files = [...(event.dataTransfer?.files ?? [])];
    if (files.length === 0) return;
    event.preventDefault();
    void this.addFiles(files);
  }

  /** Copies each file in beside the entry and puts it under the text at once, after the blocks of the text so far; the file's line is written when the entry is saved. */
  private async addFiles(files: readonly File[]): Promise<void> {
    const work = this.workId();
    if (!work) return;
    const added: EntryMedia[] = [];
    for (const file of files) {
      try {
        const path = await this.engine.importMedia(work, this.entry().id, nameOf(file), await bytesOf(file));
        added.push({ fileKind: kindOfName(path) ?? 'image', text: '', path, after: blocksOf(this.text()) });
      } catch (error) {
        sayQuietly(refusalLine(error));
      }
    }
    if (added.length > 0) this.media.update((now) => [...now, ...added]);
  }

  protected describe(index: number, text: string): void {
    this.media.update((now) => now.map((item, at) => (at === index ? { ...item, text } : item)));
  }

  protected removeMedia(index: number): void {
    this.media.update((now) => now.filter((_, at) => at !== index));
  }

  protected read(event: Event): string {
    return (event.currentTarget as HTMLInputElement).value;
  }
}

/** How many blocks a text holds: its paragraphs, parted by blank lines. */
function blocksOf(text: string): number {
  return text.trim() === '' ? 0 : text.trim().split(/\n\s*\n/).length;
}
