import { ChangeDetectionStrategy, Component, computed, input, model, output } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { BoardColumn } from '../../../engine/bindings';
import { type PartWords, everyWord, latestWord, partStatus, smallBar } from '../../../rules/story/metrics-board';

/** How many of the latest parts the list shows before «Ver todas». */
const LATEST = 5;

/** The parts with text, the last first, each with its reading time and its rhythm in small. */
@Component({
  selector: 'vv-metrics-parts',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  template: `
    <nav [attr.aria-label]="title()">
      <p class="vv-ins-h head">{{ title() }}</p>
      @for (part of listed(); track part.id) {
        <button type="button" class="vv-plain part" [attr.aria-current]="chosen() === part.id ? 'true' : null" (click)="chooses.emit(part.column)">
          <b>{{ part.place }}</b>
          <span class="small" aria-hidden="true">@for (height of part.bars; track $index) {<i [style.height.%]="height"></i>}</span>
          <span class="vv-meta state">{{ part.line }}</span>
        </button>
      }
      @if (more()) { <ki-button class="all" variant="quaternary" size="sm" (click)="every.set(true)">{{ all() }}</ki-button> }
    </nav>
  `,
  styleUrl: './parts.css',
})
export class MetricsParts {
  readonly columns = input.required<readonly BoardColumn[]>();
  readonly chosen = input.required<string | null>();
  readonly words = input.required<PartWords>();
  /** Whether the whole list is shown. */
  readonly every = model.required<boolean>();
  readonly chooses = output<BoardColumn>();
  protected readonly listed = computed(() => {
    const latest = [...this.columns()].reverse();
    return (this.every() ? latest : latest.slice(0, LATEST)).map((column) => this.row(column));
  });
  protected readonly more = computed(() => !this.every() && this.columns().length > LATEST);
  protected readonly title = computed(() => fill(es.board.latest, { latest: latestWord(this.words()), plural: this.words().plural }));
  protected readonly all = computed(() => fill(es.board.everyPart, { all: everyWord(this.words()) }));

  private row(column: BoardColumn) {
    const state = partStatus(column.status, this.words().gender).toLocaleLowerCase('es');
    return {
      column,
      id: column.part.id,
      place: column.part.place,
      bars: column.paragraphs.map((paragraph) => smallBar(paragraph.words)),
      line: [fill(es.board.minutes, { count: String(column.minutes) }), state].filter(Boolean).join(' · '),
    };
  }
}
