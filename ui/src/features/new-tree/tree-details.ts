import { ChangeDetectionStrategy, Component, input, model, output } from '@angular/core';
import { KiAlert, KiButton, KiIcon, KiIconButton, KiInput, KiTooltip } from '@kimen/angular';
import { es } from '../../copy/es';
import type { KitChoice } from '../../engine/bindings';

@Component({
  selector: 'main[vv-tree-details]',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiAlert, KiButton, KiIcon, KiIconButton, KiInput, KiTooltip],
  host: { class: 'wizard-page' },
  templateUrl: './tree-details.html',
  styleUrls: ['../../styles/wizard.css', './tree-details.css'],
})
export class TreeDetails {
  /** Every kit, the one that is chosen among them. */
  readonly kits = input<readonly KitChoice[]>([]);
  readonly kit = input<KitChoice>();
  readonly kitChosen = output<KitChoice>();
  readonly name = model.required<string>();
  readonly form = model.required<string>();
  readonly ready = input.required<boolean>();
  readonly connected = input.required<boolean>();
  readonly error = input.required<string>();
  readonly cancelled = output();
  readonly advanced = output();
  protected readonly copy = es.newTree;
  protected readonly help = es.treeHelp;
}
