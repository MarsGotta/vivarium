import { ChangeDetectionStrategy, Component, computed, inject, input, output, resource } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { BoardColumn, BoardPart, BoardRow, MetricsBoard } from '../../../engine/bindings';
import { Engine } from '../../../engine/engine.service';
import {
  type PartTarget, type PartWords, type Picked, around, marked, namesIn, oneOf, partStatus, routeOf, thatOf, timesShort,
} from '../../../rules/story/metrics-board';
import { capitalize } from '../../../rules/phrases';
import { PartNotesStore } from '../../../state/notebook/part-notes.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { Side } from '../../../shared/side';
import { MetricsDecide } from './decide';

/** A sentence that names a root, and where it is. */
interface Sentence {
  readonly key: string;
  readonly part: string;
  readonly block: number;
  readonly sentence: string;
  readonly meta: string;
  readonly pieces: readonly { text: string; mark: boolean }[];
}

/** What the author pressed on «La historia», at the right; with nothing pressed, how to read the page. */
@Component({
  selector: 'vv-metrics-side',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, MetricsDecide, Side],
  templateUrl: './side.html',
  styleUrl: './side.css',
})
export class MetricsSide {
  readonly board = input.required<MetricsBoard>();
  readonly words = input.required<PartWords>();
  readonly picked = input.required<Picked | null>();
  readonly picks = output<Picked | null>();
  readonly openPart = output<PartTarget>();
  readonly openRoot = output<string>();
  readonly openOutline = output<void>();
  private readonly engine = inject(Engine);
  private readonly openWork = inject(OpenWorkStore);
  private readonly notes = inject(PartNotesStore);
  protected readonly copy = es.board;

  private readonly at = computed(() => {
    const picked = this.picked();
    return picked && 'part' in picked ? this.board().columns.findIndex((column) => column.part.id === picked.part) : -1;
  });
  protected readonly column = computed<BoardColumn | null>(() => this.board().columns[this.at()] ?? null);
  protected readonly row = computed<BoardRow | null>(() => {
    const picked = this.picked();
    return picked && 'root' in picked ? this.board().rows.find((row) => row.id === picked.root) ?? null : null;
  });
  protected readonly shared = computed(() => {
    const picked = this.picked();
    return picked?.kind === 'shared' ? this.board().sharedNames.find((shared) => shared.key === picked.name) ?? null : null;
  });
  protected readonly line = computed(() => this.notes.note(this.column()?.part.id ?? '')?.line ?? '');
  protected readonly route = computed(() => {
    const row = this.row();
    return row ? routeOf(this.board(), row, this.words()) : null;
  });
  protected readonly cell = computed(() => {
    const row = this.row();
    const column = this.column();
    if (!row || !column) return null;
    const count = row.counts[this.at()] ?? 0;
    const read = fill(count ? this.copy.readPhrases : this.copy.open, { place: column.part.place });
    return { count, read, times: timesShort(count), ...around(this.board(), row, this.at()), state: this.stateOf(column) };
  });
  protected readonly detail = computed(() => {
    const column = this.column();
    if (!column) return null;
    return {
      over: this.groupOf(this.at()),
      names: namesIn(this.board(), this.at(), false).join(', ') || this.copy.nothing,
      reading: fill(this.copy.minutes, { count: String(column.minutes) }),
      state: this.stateOf(column),
      open: fill(this.copy.open, { place: column.part.place }),
    };
  });

  private readonly mentions = resource({
    params: () => {
      const picked = this.picked();
      const work = this.openWork.id();
      return picked?.kind === 'phrases' && work ? { work, root: picked.root } : undefined;
    },
    loader: ({ params }) => this.engine.rootMentions(params.work, params.root, null),
  });
  protected readonly phrases = computed<Sentence[] | null>(() => {
    const row = this.row();
    const column = this.column();
    if (!row || !column || !this.mentions.hasValue()) return null;
    return this.mentions.value().rows
      .filter((found) => found.branchId === column.part.id)
      .sort((a, b) => a.paragraph - b.paragraph || a.start - b.start)
      .map((found) => ({
        key: `${found.paragraph}:${found.start}`, part: found.branchId, block: found.paragraph, sentence: found.sentence,
        meta: this.paragraphName(column, found.paragraph), pieces: marked(found.sentence, row.names),
      }));
  });
  protected readonly sharedSentences = computed(() => (this.shared()?.mentions ?? []).map((found, index) => ({
    key: `${index}`, part: found.partId, block: found.block, sentence: found.sentence,
    meta: `${found.place} · ${fill(this.copy.paragraph, { n: String(found.paragraph) })}`,
    pieces: marked(found.sentence, [this.shared()?.name ?? '']),
  })));

  private paragraphName(column: BoardColumn, block: number): string {
    const at = column.paragraphs.findIndex((paragraph) => paragraph.block === block);
    return at < 0 ? '' : fill(this.copy.paragraph, { n: String(at + 1) });
  }

  private stateOf(column: BoardColumn): string {
    return capitalize(partStatus(column.status, this.words().gender));
  }

  private groupOf(at: number): string {
    let seen = 0;
    for (const group of this.board().groups) {
      seen += group.columns;
      if (at < seen) return group.label;
    }
    return '';
  }

  protected readonly gridSays = computed(() => fill(this.copy.gridSays, { one: oneOf(this.words()) }));
  protected readonly pointSays = computed(() => fill(this.copy.pointSays, { that: thatOf(this.words()) }));

  protected times(count: number): string {
    return count === 1 ? this.copy.appearsOnce : fill(this.copy.appearsMany, { count: String(count) });
  }

  protected over(row: BoardRow, part: BoardPart): string {
    return fill(this.copy.phrasesOver, { name: row.name, place: part.place });
  }

  protected decideTitle(row: BoardRow): string {
    return fill(this.copy.decideTitle, { name: row.name });
  }

  protected goPart(id: string, block: number | null = null, sentence = ''): void {
    this.openPart.emit({ id, block, sentence });
  }

  /** «Leer las frases en …», or the part itself when it does not name the root. */
  protected read(row: BoardRow, column: BoardColumn, count: number): void {
    if (count) this.picks.emit({ kind: 'phrases', root: row.id, part: column.part.id });
    else this.goPart(column.part.id);
  }

  /** ⌘↵ goes to what the panel is about. */
  protected went(): void {
    const column = this.column();
    const row = this.row();
    if (column) this.goPart(column.part.id);
    else if (row) this.openRoot.emit(row.id);
  }
}
