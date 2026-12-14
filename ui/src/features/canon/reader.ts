import { initials } from '../../rules/connections';
import { ChangeDetectionStrategy, Component, computed, effect, ElementRef, inject, input, output, signal, untracked } from '@angular/core';
import { KiButton, KiInput } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { CanonDocumentView, CanonLineView, CanonProposal } from '../../engine/bindings';
import { canonName, canonRows, cueOf, isSiteHeader, whoOf } from '../../rules/canon';

/** How many lines are drawn at first, and how many more each time the author nears the end of what is drawn. */
const FIRST = 120;
const MORE = 80;
/** What a line not drawn yet is taken to measure, so the scrollbar stands for the whole document. */
const ESTIMATE = 36;

/** What the author decided of one line: who speaks and to whom. */
export interface Confirmation {
  readonly line: string;
  readonly speaker: string | null;
  readonly addressee: string | null;
}

/** A canon document as it is read, with who speaks each line, what the AI proposes and the way to correct either. */
@Component({
  selector: 'vv-canon-reader',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiInput],
  templateUrl: './reader.html',
  styleUrl: './reader.css',
})
export class CanonReader {
  readonly view = input.required<CanonDocumentView>();
  readonly focus = input<string | null>(null);
  readonly saveFailed = input(false);
  readonly attributeMessage = input('');
  readonly confirm = output<Confirmation>();
  readonly dismiss = output<string>();
  protected readonly copy = es.canon;
  /** The lines in reading order, without the heading that only repeats a series code the page already names. */
  protected readonly rows = computed(() => {
    const rows = canonRows(this.view()).filter((row) => row.kind !== 'line' || row.line.speaker || !isSiteHeader(row.line.text));
    const code = this.view().document.title.trim().toLocaleLowerCase('es');
    const first = rows[0];
    return first?.kind === 'scene' && first.scene.title.trim().toLocaleLowerCase('es').startsWith(`${code} `) && canonName(this.view().document.title, this.copy).heading !== this.view().document.title
      ? rows.slice(1) : rows;
  });
  /** A long transcript is drawn in steps: the lines the author has come near, never the whole document at once. */
  private readonly drawn = signal({ document: '', count: FIRST });
  protected readonly shown = computed(() => this.rows().slice(0, this.limit()));
  protected readonly rest = computed(() => this.rows().length - this.shown().length);
  protected readonly estimate = ESTIMATE;
  private readonly limit = computed(() => this.drawn().document === this.view().document.id ? this.drawn().count : FIRST);
  protected readonly editing = signal<string | null>(null);
  protected readonly speakerDraft = signal('');
  protected readonly addresseeDraft = signal('');
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef);

  private readonly documentId = computed(() => this.view().document.id);

  /** Another document starts at its first line. */
  private readonly top = effect(() => {
    this.documentId();
    setTimeout(() => this.host.nativeElement.querySelector<HTMLElement>('.lines')?.scrollTo({ top: 0 }));
  });

  /** A line asked for from a search comes into view. */
  private readonly reveal = effect(() => {
    const line = this.focus();
    const rows = this.rows();
    if (line === null) return;
    const index = rows.findIndex((row) => row.kind === 'line' && row.line.id === line);
    untracked(() => {
      if (index >= this.limit()) this.drawn.set({ document: this.view().document.id, count: index + MORE });
    });
    setTimeout(() => this.host.nativeElement.querySelector<HTMLElement>(`#canon-${CSS.escape(line)}`)?.scrollIntoView({ block: 'center' }));
  });

  /** Draws more lines when the window comes within a screen of the last one drawn, or lands in the part not drawn. */
  protected grow(scroller: HTMLElement): void {
    const left = this.rest();
    if (left <= 0) return;
    const rest = scroller.querySelector<HTMLElement>('.rest');
    const drawnHeight = rest ? rest.offsetTop : scroller.scrollHeight;
    const reach = scroller.scrollTop + scroller.clientHeight * 2;
    if (reach < drawnHeight) return;
    const wanted = Math.ceil((reach - drawnHeight) / ESTIMATE) + MORE;
    this.drawn.set({ document: this.view().document.id, count: this.limit() + Math.min(left, wanted) });
  }

  protected ini(name: string | null): string | null {
    return name ? initials(name) : null;
  }

  /** A stage direction, as transcripts write them: the whole line in brackets. */
  protected isStage(line: CanonLineView): boolean {
    return !line.speaker && /^\s*\[[^\]]*\]\s*$/u.test(line.text);
  }

  /** Who speaks, as the line says it; a line nobody attributed shows its cue («Father»), or asks «¿Quién?». */
  protected who(line: CanonLineView): string {
    return whoOf(line.speaker, line.addressee) || cueOf(line.text).cue || this.copy.narration;
  }

  /** What is said, without the cue a transcript puts before it when nobody attributed the line. */
  protected said(line: CanonLineView): string {
    return line.speaker ? line.text : cueOf(line.text).said;
  }

  /** The line's number as the transcript counts it: «0412» for the anchor `l0412`. */
  protected number(id: string): string {
    return id.replace(/^[a-z]+/iu, '');
  }

  protected lineLabel(id: string): string {
    return fill(this.copy.lineAnchor, { id: this.number(id) });
  }

  protected editLabel(line: CanonLineView): string {
    return fill(this.copy.editFor, { id: line.id });
  }

  protected proposalLabel(proposal: CanonProposal): string {
    return fill(this.copy.proposal, { who: whoOf(proposal.speaker, proposal.addressee) });
  }

  protected reason(proposal: CanonProposal): string {
    return fill(this.copy.proposalReason, { reason: proposal.reason });
  }

  protected edit(line: CanonLineView): void {
    this.speakerDraft.set(line.speaker ?? cueOf(line.text).cue ?? '');
    this.addresseeDraft.set(line.addressee ?? '');
    this.editing.set(line.id);
  }

  protected read(event: Event): string {
    const field = event.target;
    return field instanceof HTMLElement && 'value' in field && typeof field.value === 'string' ? field.value : '';
  }

  protected save(event: Event, line: string): void {
    event.preventDefault();
    const speaker = this.speakerDraft().trim();
    const addressee = this.addresseeDraft().trim();
    this.editing.set(null);
    this.confirm.emit({ line, speaker: speaker || null, addressee: speaker && addressee ? addressee : null });
  }

  protected removeAttribution(line: string): void {
    this.editing.set(null);
    this.confirm.emit({ line, speaker: null, addressee: null });
  }
}
