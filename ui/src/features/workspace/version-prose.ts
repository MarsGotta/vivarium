import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import type { Block } from '../../engine/bindings';
import { markOf } from '../../rules/blocks';

/**
 * A version's prose, to be read: the same paragraphs, bold and italic and read-only blocks as the
 * editor shows, and nothing to edit. It is the prose's own element, as in the canvas.
 */
@Component({
  selector: 'vv-version-prose',
  changeDetection: ChangeDetectionStrategy.OnPush,
  host: { class: 'vv-prose version-prose' },
  templateUrl: './version-prose.html',
  styleUrl: './version-prose.css',
})
export class VersionProse {
  readonly blocks = input.required<Block[]>();

  protected markOf = markOf;
}
