import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { CloseNote } from '../../../engine/bindings';
import type { PendingThing } from '../../../rules/documents/where-things';
import { noteWhen } from '../../../rules/documents/where-we-are';
import { MarkdownLine } from '../../../shared/markdown-line';
import { Opens } from '../../../shared/opens';
import { Tip } from '../../../shared/tip';
import { InPlace } from '../in-place';

/**
 * What is pending, a row each: pointing at one says where it is, a press tells it at the right of the view and a double click goes
 * there (ComoSeUsa). Under them the note the last session closed with, written where it stands.
 */
@Component({
  selector: 'vv-where-pending',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, InPlace, MarkdownLine, Opens, Tip],
  templateUrl: './where-pending.html',
  styleUrls: ['./where-shared.css', './where-pending.css'],
  host: { '[hidden]': '!things().length && !note()' },
})
export class WherePending {
  readonly things = input.required<readonly PendingThing[]>();
  readonly note = input.required<CloseNote | null>();
  /** The one whose detail is open. */
  readonly chosen = input<string | null>(null);
  readonly picked = output<string>();
  readonly opened = output<string>();
  protected readonly copy = es.whereView;
  protected readonly noteWhen = noteWhen;
}
