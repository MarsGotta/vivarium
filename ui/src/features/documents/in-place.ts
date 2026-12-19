import {
  ChangeDetectionStrategy,
  Component,
  DestroyRef,
  ElementRef,
  Injector,
  ViewEncapsulation,
  afterNextRender,
  inject,
  input,
  output,
  signal,
  viewChild,
} from '@angular/core';
import { es } from '../../copy/es';
import { ProseEditor } from '../../editor/prose-editor';
import type { Block } from '../../engine/bindings';
import { type NewParagraph, PARAGRAPH_HOST } from '../../state/paragraph-host';
import { plainOf } from '../../rules/document-views';

function textOf(blocks: readonly Block[]): string {
  return blocks.map((block) => (block.kind === 'paragraph' ? plainOf(block.runs) : JSON.stringify(block))).join('\n');
}

/**
 * Edits one paragraph of a document where a view draws it (P19, DocVistaTexto: «Se edita donde está»). Put it on the element
 * that draws the paragraph — a card, a line, a note — with the paragraph's block id:
 *
 *   <article class="card" [vvInPlace]="card.blockId">…</article>
 *
 * A double click on the element opens the paragraph in place, in a small editor of the same kind as the document's (TipTap,
 * with bold, italic and lists; no Markdown is shown), with the caret at its end. Escape, or a click outside, saves and closes:
 * the paragraph goes back to the document's editor (provided as `PARAGRAPH_HOST`), which saves it as a block edit of that
 * paragraph through the engine's store, with the revision check of every save; another program's change brings the usual
 * question. Nothing is saved when the text did not change.
 *
 * For a paragraph that does not exist yet («Añadir»), give an empty id and `vvInPlaceNew`: the editor opens at once with
 * `start`, and what the author writes goes after `after`. `closed` says, when the editor closes, whether the text was saved.
 */
@Component({
  selector: '[vvInPlace]',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  template: `
    <div class="vv-in-place-content" [hidden]="editing()"><ng-content /></div>
    @if (editing()) {
      <div #editor class="vv-in-place-editor"></div>
    }
  `,
  styles: `
    .vv-in-place-content { display: contents; }
    .vv-in-place-content[hidden] { display: none; }
    [vvInPlace]:not(.vv-in-place-editing) { cursor: default; }
    .vv-in-place-editor { display: block; min-width: 0; }
    .vv-in-place-editor .vv-prose {
      font-family: var(--vv-font-prose);
      font-size: 14px;
      line-height: 21px;
      color: var(--vv-ink);
      outline: none;
      min-height: 21px;
    }
    .vv-in-place-editor .vv-prose p { margin: 0 0 6px; }
    .vv-in-place-editor .vv-prose p:last-child { margin: 0; }
    .vv-in-place-editing { box-shadow: 0 0 0 2px var(--vv-moss-line, var(--vv-moss)); }
  `,
  host: {
    '(dblclick)': 'open($event)',
    '(keydown)': 'key($event)',
    '[class.vv-in-place-editing]': 'editing()',
    '[attr.title]': 'editing() ? null : copy.editHint',
  },
})
export class InPlace {
  /** The paragraph the element draws, as the document's editor names it; empty for a new one. */
  readonly vvInPlace = input.required<string>();
  /** A new paragraph, opened at once. */
  readonly vvInPlaceNew = input<NewParagraph | null>(null);
  /** The editor closed: whether the text was saved. */
  readonly closed = output<boolean>();
  protected readonly copy = es.docViews;
  protected readonly editing = signal(false);
  private readonly host = inject(PARAGRAPH_HOST);
  private readonly element = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
  private readonly injector = inject(Injector);
  private readonly editorHost = viewChild<ElementRef<HTMLElement>>('editor');
  private prose: ProseEditor | null = null;
  private before = '';
  private closing = false;
  private readonly outside = (event: PointerEvent): void => {
    if (event.target instanceof Node && !this.element.contains(event.target)) void this.commit();
  };

  constructor() {
    afterNextRender(() => {
      if (this.vvInPlaceNew()) this.open();
    });
    inject(DestroyRef).onDestroy(() => this.stop());
  }

  /** Opens the paragraph in place. */
  open(event?: Event): void {
    if (this.editing() || !this.host.editable()) return;
    const fresh = this.vvInPlaceNew();
    const block = fresh ? fresh.start : this.host.block(this.vvInPlace());
    if (!block) return;
    event?.preventDefault();
    // A paragraph drawn inside another's card (a head's example inside the head) opens alone.
    event?.stopPropagation();
    window.getSelection()?.removeAllRanges();
    this.editing.set(true);
    afterNextRender(() => this.start(block), { injector: this.injector });
  }

  protected key(event: KeyboardEvent): void {
    if (event.key !== 'Escape' || !this.editing()) return;
    event.preventDefault();
    event.stopPropagation();
    void this.commit();
  }

  private start(block: Block): void {
    const element = this.editorHost()?.nativeElement;
    if (!element) return;
    const prose = new ProseEditor({
      element,
      label: this.copy.editorLabel,
      placeholder: this.copy.editorPlaceholder,
      blocks: false,
      onEdit: () => undefined,
      onSelection: () => undefined,
      onComment: () => undefined,
    });
    prose.load([block]);
    this.prose = prose;
    this.before = textOf(prose.heldBlocks());
    this.closing = false;
    document.addEventListener('pointerdown', this.outside, true);
    prose.focus();
  }

  /** Saves what changed and closes. */
  private async commit(): Promise<void> {
    const prose = this.prose;
    if (!prose || this.closing) return;
    this.closing = true;
    const blocks = prose.heldBlocks();
    const text = textOf(blocks);
    const fresh = this.vvInPlaceNew();
    const wrote = text !== this.before && text.trim() !== '';
    let saved = false;
    if (wrote) {
      saved = await this.host.put(blocks, fresh ? { after: fresh.after } : { replace: this.vvInPlace() });
    }
    this.stop();
    this.editing.set(false);
    this.closed.emit(saved);
  }

  private stop(): void {
    document.removeEventListener('pointerdown', this.outside, true);
    this.prose?.destroy();
    this.prose = null;
  }
}
