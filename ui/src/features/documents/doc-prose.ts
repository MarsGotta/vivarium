import { Directive, ElementRef, Pipe, type PipeTransform, effect, inject, input } from '@angular/core';
import { richElement } from '../../editor/rich-view';
import { DrawnViews } from '../drawn';
import type { Block, Run } from '../../engine/bindings';
import { spanishDays } from '../../rules/dates';

/** A day the author wrote `2026-12-13` is said in short Spanish («13 dic 2026») everywhere outside the editor. */
function sayDays<T extends Node>(root: T): T {
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  for (let node = walker.nextNode(); node; node = walker.nextNode()) {
    const text = node as Text;
    const said = spanishDays(text.data);
    if (said !== text.data) text.data = said;
  }
  return root;
}

/** The days of a line a view draws, said in short Spanish («13 dic 2026») and never as `2026-12-13`. */
@Pipe({ name: 'vvDays' })
export class DaysPipe implements PipeTransform {
  transform(text: string | null | undefined): string {
    return spanishDays(text ?? '');
  }
}

/** The element a block is drawn as in a view: formatted text, as the editor draws it, and never its Markdown. */
function blockElement(block: Block): HTMLElement {
  if (block.kind === 'paragraph') return richElement({ type: 'paragraph', runs: block.runs });
  if (block.kind === 'rich') return richElement(block.node);
  if (block.kind === 'fixed' && block.rule) {
    const rule = document.createElement('hr');
    rule.className = 'vv-fixed vv-rule';
    return rule;
  }
  const other = document.createElement('div');
  other.className = 'vv-fixed';
  other.textContent = block.kind === 'media' ? block.text || block.path : block.text;
  return other;
}

/** Draws one block of the author's text in the element it sits on: a note of a view, read as the author wrote it. */
@Directive({ selector: '[vvBlock]' })
export class DocBlock {
  readonly vvBlock = input.required<Block>();

  constructor() {
    const host = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
    const drawn = inject(DrawnViews);
    effect((cleanup) => {
      // Its fences are drawn inside this element, so it is a child of the host that they replace.
      host.replaceChildren(sayDays(blockElement(this.vvBlock())));
      cleanup(drawn.still(host));
    });
  }
}

/** Draws runs of the author's text, with their bold, italic and links, inside the element it sits on (a card's paragraph). */
@Directive({ selector: '[vvRuns]' })
export class DocRuns {
  readonly vvRuns = input.required<readonly Run[]>();

  constructor() {
    const host = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
    effect(() => host.replaceChildren(...sayDays(richElement({ type: 'paragraph', runs: [...this.vvRuns()] })).childNodes));
  }
}
