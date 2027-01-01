import { Directive, effect, ElementRef, inject, input } from '@angular/core';

/** Only the last item of a list, at every depth of it, and only when nothing else hangs from it. */
const ITEM = ':is(ol, ul):last-child .list-body:not(li:not(:last-child) *)';
/** Where the last word of an answer is: the last line, that of a quote, or that of the last item of a list. */
const LAST = [
  '[part="content"] > :last-child:not(ol, ul, blockquote)',
  '[part="content"] > blockquote:last-child > :last-child',
  `[part="content"] > ${ITEM}:not(:has(> :is(p, ol, ul):last-child))`,
  `[part="content"] > ${ITEM} > p:last-child`,
].map((last) => `${last}::after`).join(', ');
const SHEET = `${LAST} { content: ''; display: inline-block; width: 2px; height: 1.1em; vertical-align: -0.18em; background: var(--vv-moss); }`;

let caret: CSSStyleSheet | null = null;

/** The still bar after the last word of an answer that is being written (EstadosCarga). Kimen's own mark stands on a line under it. */
@Directive({ selector: 'ki-markdown[vvWriting]' })
export class WritingCaret {
  readonly vvWriting = input.required<boolean>();

  constructor() {
    const root = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement.shadowRoot;
    effect(() => {
      if (!root) return;
      if (!caret) {
        caret = new CSSStyleSheet();
        caret.replaceSync(SHEET);
      }
      const others = root.adoptedStyleSheets.filter((sheet) => sheet !== caret);
      root.adoptedStyleSheets = this.vvWriting() ? [...others, caret] : others;
    });
  }
}
