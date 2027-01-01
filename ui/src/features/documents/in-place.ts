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
import { KiIcon, KiIconButton } from '@kimen/angular';
import { es } from '../../copy/es';
import { ProseEditor } from '../../editor/prose-editor';
import type { Block } from '../../engine/bindings';
import { blockKey, saysNothing } from '../../rules/writing/blocks';
import { Notices } from '../../state/base/notices.store';
import { type LetGoIn, LetGoParagraphs } from '../../state/writing/let-go.store';
import { type OpenParagraph, PARAGRAPH_HOST } from '../../state/writing/paragraph-host';
import type { NewParagraph } from '../../rules/documents/new-paragraph';

/** What the blocks say, marks included: the same words made bold are a change too. */
function textOf(blocks: readonly Block[]): string {
  return JSON.stringify(blocks.map(blockKey));
}

/** What a press does something of its own on inside the element, or is another paragraph being written there. */
const OWN = 'a, button, input, label, ki-button, ki-icon-button, [role="slider"], [role="group"], [role="alertdialog"], .vv-in-place-writing';

/** The type a paragraph is written in, as a style binding takes it. */
type Type = Record<'font-family' | 'font-size' | 'line-height', string>;

/** The type of the words that take the most room in `element`: written in the same one, they do not jump when it opens. */
function typeOf(element: HTMLElement): Type | null {
  const words = document.createTreeWalker(element, NodeFilter.SHOW_TEXT);
  let most = 0;
  let type: Type | null = null;
  for (let node = words.nextNode(); node; node = words.nextNode()) {
    const style = getComputedStyle(node.parentElement ?? element);
    const room = (node.textContent?.trim().length ?? 0) * Number.parseFloat(style.fontSize) ** 2;
    if (room <= most) continue;
    most = room;
    type = { 'font-family': style.fontFamily, 'font-size': style.fontSize, 'line-height': style.lineHeight };
  }
  return type;
}

/**
 * Writes one paragraph of a document where a view draws it (ComoSeUsa: «Escribir en su sitio»). Put it on the element that
 * draws the paragraph — a card, a line, a note — with the paragraph's block id, and `data-line` when the element is the line
 * itself, with no air around it:
 *
 *   <article class="card" [vvInPlace]="card.blockId">…</article>
 *
 * A press on the element, or on the pencil that shows over it, opens the paragraph in place, in a small editor of the same
 * kind as the document's (TipTap, with bold, italic and lists; no Markdown is shown), with the caret at its end. What is marked
 * `data-stays` is the view's own (a label, a mark of a line) and is not taken away while the paragraph is written. Each change
 * goes at once to the document's editor (provided as `PARAGRAPH_HOST`), which saves it as it saves typing: on a pause, and
 * before the author leaves the document, the work or the app, as a block edit through the engine's store, with the revision
 * check of every save. When another program changed the file the words follow their paragraph to where it is now, and the usual
 * question comes only when that place is not sure. ↵, or a press outside, saves and closes, and Esc leaves the paragraph as it
 * was, with a notice that takes back what had been typed; when the save is refused it stays open.
 *
 * For a paragraph that does not exist yet («Añadir»), give an empty id and `vvInPlaceNew`: the editor opens at once with
 * `start`, and what the author writes goes after `after`. `closed` says, when the editor closes, whether the author changed the text.
 */
@Component({
  selector: '[vvInPlace]',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [KiIcon, KiIconButton],
  template: `
    <ng-content select="[data-stays]" />
    <div class="vv-in-place-content" [hidden]="editing()"><ng-content /></div>
    @if (editing()) {
      <div class="vv-in-place-writing">
        <div #editor class="vv-in-place-editor" [style]="type"></div>
        <p class="vv-meta">{{ lines() ? copy.editorLineKeys : copy.editorKeys }}</p>
      </div>
    }
    @if (vvInPlace()) {
      <ki-icon-button #pencil class="vv-in-place-pencil" [hidden]="editing()" variant="quaternary" size="xs" [label]="copy.edit" (click)="open($event)"><ki-icon name="pencil" /></ki-icon-button>
    }
  `,
  styles: `
    .vv-in-place-content { display: contents; }
    .vv-in-place-content[hidden] { display: none; }
    .vv-in-place { position: relative; cursor: text; }
    .vv-in-place-pencil { position: absolute; top: 2px; right: 2px; border-radius: 6px; background: inherit; opacity: 0; }
    .vv-in-place[data-line] > .vv-in-place-pencil { right: auto; left: calc(100% - 4px); }
    .vv-in-place-pencil[hidden] { display: none; }
    .vv-in-place:hover:not(:has(.vv-in-place:hover)) > .vv-in-place-pencil,
    .vv-in-place-pencil:focus-within { opacity: 1; }
    .vv-in-place-writing { flex: 1 1 auto; align-self: stretch; grid-column: 1 / -1; min-width: 0; }
    .vv-in-place-writing > .vv-meta { margin: 12px 0 0; font-family: var(--vv-font-ui); font-size: var(--vv-text-sm); line-height: calc(20px * var(--vv-text-scale, 1)); color: var(--vv-ink-3); text-align: left; }
    /* The field's air is around the words, which stay where they were. */
    .vv-in-place-editor {
      margin: -11px -13px 0;
      font-family: var(--vv-font-prose);
      font-size: calc(14px * var(--vv-text-scale, 1));
      line-height: calc(21px * var(--vv-text-scale, 1));
    }
    .vv-in-place-editor .vv-prose {
      box-sizing: border-box;
      min-height: calc(1lh + 22px);
      padding: 10px 12px;
      border: 1px solid var(--vv-moss);
      border-radius: 10px;
      box-shadow: 0 0 0 3px var(--vv-moss-tint);
      font: inherit;
      color: var(--vv-ink);
      outline: none;
    }
    .vv-in-place-editor .vv-prose p { margin: 0 0 6px; }
    .vv-in-place-editor .vv-prose p:last-child { margin: 0; }
    /* A heading is written in the type it was drawn in, under the air it had over it. */
    .vv-in-place-editor .vv-prose :is(h1, h2, h3, h4, h5, h6) { margin: 0; font-size: inherit; line-height: inherit; }
    .vv-prose .vv-in-place-content:has(h1, h2, h3, h4, h5, h6) + .vv-in-place-writing > .vv-in-place-editor { margin-top: calc(1.2em - 11px); }
    .vv-prose .vv-in-place-writing > .vv-meta { margin-bottom: 1em; }
    /* A new line has no words to keep where they were: its field starts under what is over it. */
    .vv-in-place-new[data-line] > .vv-in-place-writing > .vv-in-place-editor { margin-top: var(--vv-s1); }
  `,
  host: {
    '(click)': 'press($event)',
    '(keydown)': 'key($event)',
    '[class.vv-in-place]': '!!vvInPlace() && !editing()',
    '[class.vv-in-place-editing]': 'editing()',
    '[class.vv-in-place-new]': '!!vvInPlaceNew()',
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
  /** Whether the caret stands among lines, where ↵ is the next one. */
  protected readonly lines = signal(false);
  protected type: Type | null = null;
  private readonly host = inject(PARAGRAPH_HOST);
  private readonly element = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
  private readonly injector = inject(Injector);
  private readonly notices = inject(Notices);
  private readonly gone = inject(LetGoParagraphs);
  private readonly editorHost = viewChild<ElementRef<HTMLElement>>('editor');
  private readonly pencil = viewChild<unknown, ElementRef<HTMLElement>>('pencil', { read: ElementRef });
  private prose: ProseEditor | null = null;
  /** The paragraph in the document's editor, from the press until the small editor closes. */
  private paragraph: OpenParagraph | null = null;
  /** What the document read where the paragraph is written, when it opened. */
  private taken: Omit<LetGoIn, 'words'> = { was: null, after: null, document: '' };
  private before = '';
  private written = false;
  private closing = false;
  /** Whether the caret was here when the text was held for a moment: it comes back when the text opens again. */
  private focused = false;
  /** Whether the press under way began outside. It ends the writing once it is let go, so that what was pressed is still under it. */
  private outside = false;
  private readonly down = (event: PointerEvent): void => {
    const on = event.target;
    // The menu of the text is over the paragraph and acts on it.
    this.outside = on instanceof Element && !on.closest('[data-text-menu]') && !this.element.contains(on);
  };
  private readonly up = (): void => {
    if (this.outside) void this.leave();
  };

  constructor() {
    afterNextRender(() => {
      if (this.vvInPlaceNew()) this.open();
    });
    // Whatever takes the view away, what was typed is in the document's editor already, which saves it.
    inject(DestroyRef).onDestroy(() => this.release());
  }

  /** A press on what the element draws, unless it is on something that answers by itself or ends a selection of its words. */
  protected press(event: MouseEvent): void {
    const on = event.target;
    if (event.defaultPrevented || !(on instanceof Element)) return;
    if (this.editing()) {
      // The air around the field is the field's.
      if (!on.closest('.vv-in-place-editor')) this.prose?.focusCaret();
      return;
    }
    const own = on.closest(OWN);
    if (own && this.element.contains(own)) return;
    if (window.getSelection()?.isCollapsed === false) return;
    this.open(event);
  }

  /** Opens the paragraph in place. */
  open(event?: Event): void {
    const fresh = this.vvInPlaceNew();
    if (this.editing() || !(fresh || this.host.block(this.vvInPlace()))) return;
    // A paragraph drawn inside another's card (a head's example inside the head) opens alone.
    event?.preventDefault();
    void this.begin(fresh);
  }

  protected key(event: KeyboardEvent): void {
    if (event.key !== 'Escape' || !this.editing()) return;
    event.preventDefault();
    event.stopPropagation();
    void this.letGo();
  }

  /** The paragraph reads as it did when it opened, whatever of it was saved on a pause; what had been typed can be taken back. */
  private async letGo(): Promise<void> {
    const words = this.written ? (this.prose?.heldBlocks() ?? []) : [];
    this.written = false;
    this.paragraph?.write(null);
    const said = words.every(saysNothing) ? null : this.gone.offer(this.host, { ...this.taken, words });
    if (await this.leave(true)) return;
    // It could not be saved as it was: it stays open, and the document goes on holding what is on the screen.
    this.notices.drop(said);
    this.typed();
  }

  private async begin(fresh: NewParagraph | null): Promise<void> {
    // The paragraph the author comes from is being saved: this one opens once that one closed.
    await this.host.free();
    if (this.editing()) return;
    const place = fresh ? { after: fresh.after } : { replace: this.vvInPlace() };
    const block = fresh ? fresh.start : this.host.block(this.vvInPlace());
    this.paragraph = block && this.host.editable() ? this.host.open(place, { editable: (on) => this.hold(!on), lost: () => this.close() }) : null;
    if (!block || !this.paragraph) {
      if (fresh) this.closed.emit(false);
      return;
    }
    this.taken = this.reading(fresh, block);
    this.type = typeOf(this.element);
    this.editing.set(true);
    afterNextRender(() => this.start(block), { injector: this.injector });
  }

  /** What the document reads where the paragraph is about to be written. */
  private reading(fresh: NewParagraph | null, block: Block): Omit<LetGoIn, 'words'> {
    const after = fresh?.after ? this.host.block(fresh.after) : null;
    return { was: fresh ? null : block, after, document: this.host.document() };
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
      onSelection: () => this.lines.set(this.prose?.writing.inLines() ?? false),
      onComment: () => undefined,
      onEnd: () => void this.leave(true),
    });
    prose.load([block]);
    this.prose = prose;
    this.before = textOf(prose.heldBlocks());
    document.addEventListener('pointerdown', this.down, true);
    document.addEventListener('pointerup', this.up, true);
    prose.focus();
    this.lines.set(prose.writing.inLines());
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

  /** Saves what was typed and closes; when it cannot be saved, the paragraph stays open with its words, and this says false. Left with a key, the focus is its pencil's. */
  private async leave(keyed = false): Promise<boolean> {
    if (!this.paragraph || this.closing) return true;
    this.closing = true;
    const saved = await this.paragraph.save().catch(() => false);
    this.closing = false;
    if (!saved) return false;
    if (!this.paragraph) return true;
    this.close();
    if (keyed) afterNextRender(() => this.pencil()?.nativeElement.focus(), { injector: this.injector });
    return true;
  }

  private close(): void {
    this.release();
    this.editing.set(false);
    this.closed.emit(this.written);
  }

  private release(): void {
    document.removeEventListener('pointerdown', this.down, true);
    document.removeEventListener('pointerup', this.up, true);
    this.paragraph?.close();
    this.paragraph = null;
    this.prose?.destroy();
    this.prose = null;
  }
}
