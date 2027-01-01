import { ChangeDetectionStrategy, Component, ElementRef, effect, inject, input } from '@angular/core';
import { richElement } from '../../../editor/rich-view';
import { breakElement } from '../../../editor/scene-breaks';
import { DrawnViews } from '../../documents';
import type { Block } from '../../../engine/bindings';
import { markOf } from '../../../rules/writing/release';

/** The line that says a block is only for her, or that it goes out, belongs to the block under it: no version reads it as text. */
const isText = (block: Block): boolean => block.kind !== 'fixed' || markOf(block.text) === null;

/** The element a block of a version is drawn as: formatted text, a rule, or a block the editor cannot model, as its source. */
function blockElement(block: Block): HTMLElement {
  if (block.kind === 'paragraph') return richElement({ type: 'paragraph', runs: block.runs });
  if (block.kind === 'rich') return richElement(block.node);
  if (block.kind === 'media') {
    const media = document.createElement('div');
    media.className = 'vv-fixed';
    media.textContent = block.text || block.path;
    return media;
  }
  if (block.rule) return breakElement(block.text);
  const fixed = document.createElement('div');
  fixed.className = 'vv-fixed';
  fixed.textContent = block.text;
  return fixed;
}

/**
 * A version's prose, to be read: the same paragraphs, marks, headings, lists, quotes, tables, code and read-only blocks
 * as the editor shows, and nothing to edit. It is the prose's own element, as in the canvas.
 */
@Component({
  selector: 'vv-version-prose',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: '',
  host: { class: 'vv-prose version-prose' },
  styleUrl: './version-prose.css',
})
export class VersionProse {
  readonly blocks = input.required<Block[]>();

  constructor() {
    const host = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
    const drawn = inject(DrawnViews);
    effect((cleanup) => {
      host.replaceChildren(...this.blocks().filter(isText).map(blockElement));
      cleanup(drawn.still(host));
    });
  }
}
