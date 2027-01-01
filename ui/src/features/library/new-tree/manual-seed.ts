import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiAlert, KiButton, KiTextarea } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { Zeed } from '../../../engine/bindings';

/** The seed written by hand, with no AI: the questions of the species, one field each. */
@Component({
  selector: 'main[vv-manual-seed]',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiAlert, KiButton, KiTextarea],
  templateUrl: './manual-seed.html',
  styleUrls: ['../../../styles/wizard.css', './new-tree.css'],
})
export class ManualSeed {
  readonly zeed = input.required<Zeed>();
  readonly fields = input.required<readonly { key: keyof Zeed; label: string }[]>();
  readonly error = input.required<string>();
  readonly saving = input.required<boolean>();
  readonly connected = input.required<boolean>();
  readonly edited = output<{ key: keyof Zeed; value: string }>();
  readonly created = output();
  readonly conversed = output();
  readonly connect = output();
  protected readonly copy = es.newTree;
}
