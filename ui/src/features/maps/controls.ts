import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { KiButton, KiButtonGroup, KiCheckbox, KiCheckboxGroup } from '@kimen/angular';
import { MapPicker } from './chapter-picker';
import { agree, es, fill } from '../../copy/es';
import type { MapGroup, MapView, RootType } from '../../engine/bindings';

@Component({
  selector: 'vv-map-controls',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiButtonGroup, KiCheckbox, KiCheckboxGroup, MapPicker],
  templateUrl: './controls.html',
  styles: `
    .controls {
      position: absolute;
      left: var(--vv-s5);
      top: var(--vv-s5);
      width: 232px;
      padding: 14px;
      display: flex;
      flex-direction: column;
      gap: 14px;
    }

    ki-button-group { display: flex; }

    .picker { display: flex; flex-direction: column; gap: 4px; }

    ki-button.new { align-self: flex-start; }
  `,
})
export class MapControls {
  readonly view = input.required<MapView>();
  readonly general = input.required<boolean>();
  readonly groupOption = input<MapGroup>();
  readonly filters = input.required<ReadonlyMap<string, boolean>>();
  readonly suggestions = input.required<boolean>();
  /** Whether the work's kit has relationships, so that the map can offer to make one. */
  readonly canRelate = input.required<boolean>();
  readonly scope = output<string | null>();
  readonly typeToggled = output<string>();
  readonly suggestionsToggled = output<void>();
  readonly newRelation = output<void>();
  protected readonly copy = es.maps;
  protected readonly scopeHint = computed(() => {
    const level = this.view().groupLevel;
    return level ? fill(agree(this.copy.scopeHint, level.gender), { level: level.noun }) : '';
  });

  protected checked(kind: RootType): boolean {
    return this.filters().get(kind.id) ?? !kind.mapHidden;
  }
}
