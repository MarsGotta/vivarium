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
import { blockKey } from '../../rules/blocks';
import { type NewParagraph, type OpenParagraph, PARAGRAPH_HOST } from '../../state/paragraph-host';

/** What the blocks say, marks included: the same words made bold are a change too. */
function textOf(blocks: readonly Block[]): string {
  return JSON.stringify(blocks.map(blockKey));
}

/**
 * Edits one paragraph of a document where a view draws it (P19, DocVistaTexto: «Se edita donde está»). Put it on the element
 * that draws the paragraph — a card, a line, a note — with the paragraph's block id:
 *
 *   <article class="card" [vvInPlace]="card.blockId">…</article>
 *
 * A double click on the element opens the paragraph in place, in a small editor of the same kind as the document's (TipTap,
 * with bold, italic and lists; no Markdown is shown), with the caret at its end. Each change goes at once to the document's
 * editor (provided as `PARAGRAPH_HOST`), which saves it as it saves typing: on a pause, and before the author leaves the
 * document, the work or the app, as a block edit through the engine's store, with the revision check of every save. When another
 * program changed the file the words follow their paragraph to where it is now, and the usual question comes only when that
 * place is not sure. Escape, or a click outside, saves and closes; when the save is refused the paragraph stays open.
 *
 * For a paragraph that does not exist yet («Añadir»), give an empty id and `vvInPlaceNew`: the editor opens at once with
 * `start`, and what the author writes goes after `after`. `closed` says, when the editor closes, whether the author changed the text.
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
      font-size: calc(14px * var(--vv-text-scale, 1));
      line-height: calc(21px * var(--vv-text-scale, 1));
      color: var(--vv-ink);
      outline: none;
      min-height: calc(21px * var(--vv-text-scale, 1));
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
  /** The editor closed: whether the author changed the text. */
  readonly closed = output<boolean>();
  protected readonly copy = es.docViews;
  protected readonly editing = signal(false);
  private readonly host = inject(PARAGRAPH_HOST);
  private readonly element = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
  private readonly injector = inject(Injector);
  private readonly editorHost = viewChild<ElementRef<HTMLElement>>('editor');
  private prose: ProseEditor | null = null;
  /** The paragraph in the document's editor, from the double click until the small editor closes. */
  private paragraph: OpenParagraph | null = null;
  private before = '';
  private written = false;
  private closing = false;
  /** Whether the caret was here when the text was held for a moment: it comes back when the text opens again. */
  private focused = false;
  private readonly outside = (event: PointerEvent): void => {
    // The menu of the text is over the paragraph and acts on it.
    if (event.target instanceof Element && event.target.closest('[data-text-menu]')) return;
    if (event.target instanceof Node && !this.element.contains(event.target)) void this.leave();
  };

  constructor() {
    afterNextRender(() => {
      if (this.vvInPlaceNew()) this.open();
    });
    // Whatever takes the view away, what was typed is in the document's editor already, which saves it.
    inject(DestroyRef).onDestroy(() => this.release());
  }

  /** Opens the paragraph in place. */
  open(event?: Event): void {
    if (this.editing()) return;
    const fresh = this.vvInPlaceNew();
    const block = fresh ? fresh.start : this.host.block(this.vvInPlace());
    if (!block || !this.host.editable()) {
      if (fresh) this.closed.emit(false);
      return;
    }
    event?.preventDefault();
    // A paragraph drawn inside another's card (a head's example inside the head) opens alone.
    event?.stopPropagation();
    window.getSelection()?.removeAllRanges();
    void this.begin(fresh);
  }

  protected key(event: KeyboardEvent): void {
    if (event.key !== 'Escape' || !this.editing()) return;
    event.preventDefault();
    event.stopPropagation();
    void this.leave();
  }

  private async begin(fresh: NewParagraph | null): Promise<void> {
    // The paragraph the author comes from is being saved: this one opens once that one closed.
    await this.host.free();
    if (this.editing()) return;
    const place = fresh ? { after: fresh.after } : { replace: this.vvInPlace() };
    const block = fresh ? fresh.start : this.host.block(this.vvInPlace());
    this.paragraph = block && this.host.open(place, { editable: (on) => this.hold(!on), lost: () => this.close() });
    if (!block || !this.paragraph) {
      if (fresh) this.closed.emit(false);
      return;
    }
    this.editing.set(true);
    afterNextRender(() => this.start(block), { injector: this.injector });
  }

  private start(block: Block): void {
    const element = this.editorHost()?.nativeElement;
    if (!element || !this.paragraph) return;
    const prose = new ProseEditor({
      element,
      label: this.copy.editorLabel,
      placeholder: this.copy.editorPlaceholder,
      blocks: false,
      onEdit: () => this.typed(),
      onSelection: () => undefined,
      onComment: () => undefined,
    });
    prose.load([block]);
    this.prose = prose;
    this.before = textOf(prose.heldBlocks());
    document.addEventListener('pointerdown', this.outside, true);
    prose.focus();
  }

  private typed(): void {
    const blocks = this.prose?.heldBlocks() ?? [];
    this.written = textOf(blocks) !== this.before;
    this.paragraph?.write(this.written ? blocks : null);
  }

  /** The document cannot be typed into for a moment, and then can again. */
  private hold(held: boolean): void {
    if (held && this.prose?.hasFocus()) this.focused = true;
    this.prose?.setEditable(!held);
    if (held || !this.focused) return;
    this.focused = false;
    this.prose?.focusCaret();
  }

  /** Saves what was typed and closes; when it cannot be saved, the paragraph stays open with its words. */
  private async leave(): Promise<void> {
    if (!this.paragraph || this.closing) return;
    this.closing = true;
    const saved = await this.paragraph.save().catch(() => false);
    this.closing = false;
    if (saved && this.paragraph) this.close();
  }

  private close(): void {
    this.release();
    this.editing.set(false);
    this.closed.emit(this.written);
  }

  private release(): void {
    document.removeEventListener('pointerdown', this.outside, true);
    this.paragraph?.close();
    this.paragraph = null;
    this.prose?.destroy();
    this.prose = null;
  }
}
