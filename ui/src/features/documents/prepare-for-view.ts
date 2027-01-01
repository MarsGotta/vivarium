import { ChangeDetectionStrategy, Component, computed, effect, inject, input, output, signal, untracked } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { ParagraphProposal, ReviewStage, ViewDocument, ViewMarksOutcome } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { ConnectionsStore } from '../../state/team/connections.store';
import { PracticeStore } from '../../state/voice/practice.store';
import { ViewMarksStore, viewMarksKey } from '../../state/team/view-marks.store';
import { EngineWritesStore } from '../../state/writing/engine-writes.store';
import { EditorSessionStore } from '../../state/writing/editor-session.store';
import { ParagraphProposalCard } from './paragraph-proposal-card';
import { Waits } from '../../shared/waits';
import { Thinking } from '../../shared/thinking';

/**
 * «Preparar para la vista» (P19, DocVistaTexto): the AI proposes the bold names and the status marks («(decidido)»,
 * «(propuesta)», «(se guarda para el final)») an old document lacks, and the author accepts or sets aside each paragraph,
 * seeing its exact old and new raw text with the change in red and green. Nothing runs by itself, the run never blocks
 * the editor (a quiet line with «Detener» while it reads), and an accepted paragraph is written alone, through the store.
 *
 * Where it goes: in a document's Vista, right above «Sin clasificar», shown while the view leaves paragraphs there. The Vista
 * frame provides the document and `notes`, the number of paragraphs under «Sin clasificar» (`VIEW_MARKS`), and `vv-view-marks`
 * draws it there, or at the end of a view with no «Sin clasificar» of its own (Dónde estamos).
 */
@Component({
  selector: 'vv-prepare-for-view',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, ParagraphProposalCard, Thinking, Waits],
  templateUrl: './prepare-for-view.html',
  styleUrl: './prepare-for-view.css',
})
export class PrepareForView {
  /** The document: one of the work's (`zeed.md`, `tone.md`, `outline.md`, `where-we-are.md`) or the space's practice guide. */
  readonly document = input.required<ViewDocument | null>();
  /** How many paragraphs the Vista leaves under «Sin clasificar»; while null, the engine's count of paragraphs with no mark stands in. */
  readonly notes = input<number | null>(null);
  /** A proposal was accepted: the document's text changed. */
  readonly accepted = output<void>();

  private readonly engine = inject(Engine);
  private readonly writes = inject(EngineWritesStore);
  private readonly session = inject(EditorSessionStore);
  private readonly practice = inject(PracticeStore);
  protected readonly copy = es.viewMarks;
  protected readonly connected = inject(ConnectionsStore).anyConnected;
  protected readonly needsAi = es.branchMenu.needsAi;
  protected readonly noAi = es.branchMenu.noAi;
  private readonly marks = inject(ViewMarksStore);
  protected readonly busy = signal(false);
  private readonly unmarked = signal(0);
  protected readonly proposals = signal<readonly ParagraphProposal[]>([]);
  protected readonly note = signal('');
  private readonly key = computed(() => viewMarksKey(this.document()));
  /** The run goes on in the store, whichever Vista of the document started it: turning to «Texto» and back keeps it. */
  protected readonly running = computed(() => this.key() !== '' && this.marks.running() === this.key());
  private asked = 0;

  /** The button shows while the view leaves paragraphs under «Sin clasificar». */
  protected readonly offered = computed(() => (this.notes() ?? this.unmarked()) > 0);
  protected readonly shown = computed(() =>
    this.key() !== '' && (this.offered() || this.running() || this.proposals().length > 0 || this.note() !== ''),
  );

  constructor() {
    effect(() => {
      this.key();
      untracked(() => {
        this.note.set('');
        this.proposals.set([]);
        this.unmarked.set(0);
        void this.refresh();
      });
    });
    // A run of this document ended, here or in a Vista no longer on screen: what it proposed is read, and how it ended said.
    effect(() => {
      const ended = this.marks.ended();
      untracked(() => {
        if (ended && ended.key === this.key()) void this.refresh().then(() => this.note.set(this.outcome(ended.outcome)));
      });
    });
    // A save of the document may put what waits out of date, or mark what had no mark: both are read again when one lands.
    effect(() => {
      this.session.savedSerial();
      this.practice.view();
      untracked(() => {
        if (!this.busy()) void this.refresh();
      });
    });
  }

  /** Reads again how many paragraphs carry no mark and what waits for the author. */
  private async refresh(): Promise<void> {
    const document = this.document();
    const ticket = ++this.asked;
    if (!document) return;
    try {
      const waiting = this.engine.paragraphProposals(document).catch(() => null);
      const [reading, proposals] = await Promise.all([this.engine.viewMarksReading(document), waiting]);
      if (ticket !== this.asked) return;
      this.unmarked.set(reading.unmarked);
      // The examples of the Tono's heads wait on their cards; here only the marks.
      this.proposals.set((proposals ?? []).filter((proposal) => proposal.kind === 'marks'));
      // What waits is there and cannot be read: it is said, never shown as nothing waiting.
      if (!proposals) this.note.set(this.copy.unreadable);
    } catch {
      if (ticket === this.asked) this.proposals.set([]);
    }
  }

  protected start(): void {
    const document = this.document();
    if (!document || this.running() || !this.connected()) return;
    this.note.set('');
    void this.marks.run(document);
  }

  private outcome(outcome: ViewMarksOutcome | null): string {
    if (!outcome) return this.copy.busy;
    if (outcome.stage !== 'done') return this.stopped(outcome.stage);
    const found = this.proposals().length > 0 ? this.copy.found : this.copy.foundNone;
    if (outcome.refused === 0) return found;
    return `${found} ${outcome.refused === 1 ? this.copy.refusedOne : fill(this.copy.refusedMany, { count: String(outcome.refused) })}`;
  }

  /** What a run that did not end on its own says. */
  private stopped(stage: ReviewStage): string {
    switch (stage) {
      case 'cancelled':
        return this.copy.stopped;
      case 'missing':
      case 'outdated':
      case 'signedOut':
        return this.copy.offline;
      default:
        return this.copy.failed;
    }
  }

  protected stop(): Promise<void> {
    return this.marks.stop();
  }

  protected async accept(proposal: ParagraphProposal): Promise<void> {
    const document = this.document();
    if (!document || this.busy() || proposal.stale) return;
    this.busy.set(true);
    try {
      const done = await this.saved(document, () => this.marks.accept(document, proposal.id));
      this.note.set(done ? '' : this.copy.acceptFailed);
      if (done) this.accepted.emit();
    } catch {
      this.note.set(this.copy.acceptFailed);
    }
    await this.refresh();
    this.busy.set(false);
  }

  protected async dismiss(proposal: ParagraphProposal): Promise<void> {
    const document = this.document();
    if (!document || this.busy()) return;
    this.busy.set(true);
    try {
      await this.marks.dismiss(document, proposal.id);
      this.note.set('');
    } catch {
      this.note.set(this.copy.dismissFailed);
    }
    await this.refresh();
    this.busy.set(false);
  }

  /** Writes through the engine with what the editor holds saved first, and the document read again after. */
  private saved(document: ViewDocument, change: () => Promise<void>): Promise<boolean> {
    return document.kind === 'work' ? this.writes.changeSavedPart(document.id, change) : this.practice.changeSaved(change);
  }
}
