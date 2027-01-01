import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { KiAlert, KiIcon, KiIconButton } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import { LEVEL_LIMIT, type LevelDraft, named, repeated } from '../../../rules/tree/level-form';
import { readsAs } from '../../../rules/tree/level-reads';
import { Segments, type Segment } from '../../../shared/segments';

/** The levels of a tree, from the outside in: their name, their plural and «el» or «la» (NuevaObraLibre, AjustesArbol). */
@Component({
  selector: 'vv-level-rows',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiAlert, KiIcon, KiIconButton, Segments],
  templateUrl: './level-rows.html',
  styleUrl: './level-rows.css',
})
export class LevelRows {
  readonly levels = input.required<readonly LevelDraft[]>();
  /** The names of the columns stand over the rows in «Ajustes del árbol»; the new tree has none. */
  readonly headed = input(true);
  /** What the button that adds a level says, where it is not «Añadir un nivel encima». */
  readonly addLabel = input('');
  /** A change of the whole list, once she leaves a field or presses a button. */
  readonly changed = output<readonly LevelDraft[]>();
  /** She is done with what she was writing. */
  readonly committed = output();
  /** She asks for a level above the others. */
  readonly added = output();
  /** She asks to take one away, by its place. */
  readonly removed = output<number>();
  protected readonly copy = es.levels;
  protected readonly genders: readonly Segment<'masculine' | 'feminine'>[] = [{ value: 'masculine', label: es.levels.el }, { value: 'feminine', label: es.levels.la }];
  protected readonly more = computed(() => this.levels().length < LEVEL_LIMIT);
  protected readonly taken = computed(() => {
    const name = repeated(this.levels());
    return name === null ? '' : fill(this.copy.taken, { name });
  });
  /** A plural and an «el» or «la» it has proposed, under a name she has just written. */
  protected readonly proposing = computed(() => this.levels().some((draft) => draft.proposed && draft.singular.trim() !== ''));
  /** «Nueva lección», «Aprobar la lección» and «7 de 14 lecciones aprobadas». */
  protected readonly reads = computed(() => readsAs(this.levels()));

  private set(at: number, change: (draft: LevelDraft) => LevelDraft): void {
    this.changed.emit(this.levels().map((draft, place) => (place === at ? change(draft) : draft)));
  }

  protected name(at: number, singular: string): void {
    this.set(at, (draft) => named(draft, singular));
  }

  protected plural(at: number, plural: string): void {
    this.set(at, (draft) => ({ ...draft, plural, proposed: false }));
  }

  protected gender(at: number, gender: 'masculine' | 'feminine'): void {
    this.set(at, (draft) => ({ ...draft, gender, proposed: false }));
  }
}
