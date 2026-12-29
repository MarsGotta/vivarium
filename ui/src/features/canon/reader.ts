import { ChangeDetectionStrategy, Component, computed, effect, ElementRef, inject, input, linkedSignal, output, signal, untracked } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { CanonDocumentView, CanonLineView } from '../../engine/bindings';
import { canonName, canonRows, cueOf, isSiteHeader } from '../../rules/canon';
import { isMaterial, pathOfDocument, underlinedWords } from '../../rules/material';
import { LineActions } from './line-actions';
import { type Confirmation, LineEditor } from './line-editor';
import { LineProposal } from './proposal';
import { LineWho } from './who';
import { PdfPage } from './pdf-page';

/** How many lines are drawn at first, and how many more each time the author nears the end of what is drawn. */
const FIRST = 120;
const MORE = 80;
/** What a line not drawn yet is taken to measure, so the scrollbar stands for the whole document. */
const ESTIMATE = 36;


/** A key as the views name it: «ArrowDown», «meta+shift+a». */
function keyName(event: KeyboardEvent): string {
  if (!event.metaKey || event.altKey || event.ctrlKey) return event.key;
  return `meta+${event.shiftKey ? 'shift+' : ''}${event.key.toLowerCase()}`;
}

/** What is done with a line. */
export interface LineAction {
  readonly action: 'cite' | 'root' | 'copy' | 'underline';
  readonly line: CanonLineView;
}

/** A canon document as it is read, with who speaks each line, what the AI proposes and the way to correct either. */
@Component({
  selector: 'vv-canon-reader',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, LineActions, LineEditor, LineProposal, LineWho, PdfPage],
  templateUrl: './reader.html',
  styleUrl: './reader.css',
})
export class CanonReader {
  readonly view = input.required<CanonDocumentView>();
  readonly workId = input.required<string>();
  /** What «Citar en …» names the open text; empty when there is none to quote into. */
  readonly cite = input('');
  readonly focus = input<string | null>(null);
  readonly saveFailed = input(false);
  readonly attributeMessage = input('');
  readonly confirm = output<Confirmation>();
  readonly dismiss = output<string>();
  /** What the author does with the line she chose. */
  readonly acted = output<LineAction>();
  protected readonly copy = es.canon;
  protected readonly words = es.material;
  protected readonly chosen = signal<string | null>(null);
  protected readonly path = computed(() => pathOfDocument(this.view().document.id));
  /** Whether the lines say who speaks: a transcript's do, a page's or a document's are read as text. */
  protected readonly spoken = computed(() => {
    const kind = this.view().document.kind;
    return kind === null || kind === 'interview' || kind === 'transcript';
  });
  /** A thing of the material names who speaks as its board does; a transcript of the canon keeps its own. */
  protected readonly thing = computed(() => isMaterial(this.view().document.id));
  protected readonly paged = computed(() => this.view().document.pages !== null && this.thing());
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
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef);

  private readonly documentId = computed(() => this.view().document.id);
  /** The page being read: the last one whose start has passed the upper part of what is seen. */
  private readonly page = linkedSignal({ source: this.documentId, computation: () => 1 });
  /** «Página 3 de 8 · 2 subrayados». */
  protected readonly where = computed(() => {
    const { pages, underlined } = this.view().document;
    const at = fill(es.material.pageAlt, { page: String(this.page()), pages: String(pages) });
    return [at, underlinedWords(underlined.length)].filter(Boolean).join(' · ');
  });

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

  protected look(scroller: HTMLElement): void {
    if (!this.paged()) return;
    const reading = scroller.getBoundingClientRect().top + scroller.clientHeight / 3;
    const passed = [...scroller.querySelectorAll<HTMLElement>('[data-page]')].filter((page) => page.getBoundingClientRect().top <= reading);
    this.page.set(Number(passed.at(-1)?.dataset['page'] ?? 1));
  }

  /** Esc on the actions closes them and nothing else. */
  protected leave(event: Event): void {
    this.chosen.set(null);
    event.stopPropagation();
  }

  /** The time of a line, or its number in a transcript. */
  protected at(line: CanonLineView): string {
    if (line.time) return line.time;
    return this.spoken() ? this.number(line.id) : '';
  }

  /** The page a heading of a PDF opens; 0 where there is none to draw. */
  protected pageOf(title: string): number {
    if (!this.paged()) return 0;
    return Number(title.replace(/^\D+/u, '')) || 0;
  }

  protected under(line: CanonLineView): boolean {
    return this.view().document.underlined.includes(line.id);
  }

  protected choose(line: CanonLineView): void {
    this.chosen.set(line.id);
    setTimeout(() => this.host.nativeElement.querySelector<HTMLElement>('.over')?.scrollIntoView({ block: 'nearest' }));
  }

  protected act(action: LineAction['action'], line: CanonLineView): void {
    this.acted.emit({ action, line });
  }

  /**
   * The keys of the views: the arrows pass from a line to the next, ↵ opens what can be done with it, esc closes it,
   * ⇧⌘A adds it to a root and ⌘U underlines it.
   */
  protected key(event: KeyboardEvent, line: CanonLineView): void {
    const run = this.keys(event, line)[keyName(event)];
    if (!run) return;
    run();
    event.preventDefault();
    event.stopPropagation();
  }

  private keys(event: KeyboardEvent, line: CanonLineView): Partial<Record<string, () => void>> {
    return {
      ArrowDown: () => this.step(event, 1),
      ArrowUp: () => this.step(event, -1),
      Enter: event.target === event.currentTarget ? () => this.choose(line) : undefined,
      Escape: this.chosen() ? () => this.chosen.set(null) : undefined,
      'meta+shift+a': () => this.act('root', line),
      'meta+u': this.paged() ? () => this.act('underline', line) : undefined,
    };
  }

  private step(event: KeyboardEvent, by: number): void {
    const rows = [...this.host.nativeElement.querySelectorAll<HTMLElement>('.line')];
    const at = rows.indexOf(event.currentTarget as HTMLElement);
    rows[at + by]?.focus();
  }

  /** A stage direction, as transcripts write them: the whole line in brackets. */
  protected isStage(line: CanonLineView): boolean {
    return !line.speaker && /^\s*\[[^\]]*\]\s*$/u.test(line.text);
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

  protected edit(line: CanonLineView): void {
    this.editing.set(line.id);
  }

  protected attributed(change: Confirmation): void {
    this.editing.set(null);
    this.confirm.emit(change);
  }
}
