import { ChangeDetectionStrategy, Component, computed, input, model, output } from '@angular/core';
import { KiAlert, KiButton, KiIcon, KiIconButton, KiInput, KiTooltip } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { KitChoice } from '../../../engine/bindings';
import { LevelRows } from '../../tree';
import { level, type LevelDraft } from '../../../rules/tree/level-form';
import { DIVISIONS, divisionLevels, type Division } from '../../../rules/tree/divisions';

@Component({
  selector: 'main[vv-tree-details]',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiAlert, KiButton, KiIcon, KiIconButton, KiInput, KiTooltip, LevelRows],
  host: { class: 'wizard-page' },
  templateUrl: './tree-details.html',
  styleUrls: ['../../../styles/wizard.css', './tree-details.css'],
})
export class TreeDetails {
  /** Every kit, the one that is chosen among them. */
  readonly kits = input<readonly KitChoice[]>([]);
  readonly kit = input<KitChoice>();
  readonly kitChosen = output<KitChoice>();
  readonly name = model.required<string>();
  readonly form = model.required<string>();
  readonly division = input.required<Division>();
  readonly levels = input.required<readonly LevelDraft[]>();
  readonly divided = output<{ division?: Division; levels: readonly LevelDraft[] }>();
  readonly ready = input.required<boolean>();
  readonly connected = input.required<boolean>();
  readonly error = input.required<string>();
  readonly cancelled = output();
  readonly advanced = output();
  protected readonly copy = es.newTree;
  protected readonly help = es.treeHelp;
  protected readonly divisions = DIVISIONS;
  protected readonly ways = es.divisions;

  /** Libre comes first (NuevaObra). */
  protected readonly ordered = computed(() => [...this.kits()].sort((one, other) => Number(other.ownLevels) - Number(one.ownLevels)));

  protected above(): readonly LevelDraft[] {
    return [level(), ...this.levels()];
  }

  protected without(at: number): readonly LevelDraft[] {
    return this.levels().filter((_, place) => place !== at);
  }

  protected divide(division: Division): void {
    this.divided.emit({ division, levels: divisionLevels(division) });
  }
}
