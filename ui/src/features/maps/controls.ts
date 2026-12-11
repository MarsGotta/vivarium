import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { KiButton, KiButtonGroup, KiCheckbox, KiCheckboxGroup, KiOption, KiSelect } from '@kimen/angular';
import { agree, es, fill } from '../../copy/es';
import type { MapGroup, MapView, RootType } from '../../engine/bindings';

@Component({
  selector: 'vv-map-controls',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiButtonGroup, KiCheckbox, KiCheckboxGroup, KiOption, KiSelect],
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
  `,
})
export class MapControls {
  readonly view = input.required<MapView>();
  readonly general = input.required<boolean>();
  readonly groupOption = input<MapGroup>();
  readonly filters = input.required<ReadonlyMap<string, boolean>>();
  readonly scope = output<string | null>();
  readonly typeToggled = output<string>();
  protected readonly copy = es.maps;
  protected readonly scopeHint = computed(() => {
    const level = this.view().groupLevel;
    return level ? fill(agree(this.copy.scopeHint, level.gender), { level: level.noun }) : '';
  });

  protected chooseScope(event: Event): void {
    const value = (event.currentTarget as HTMLSelectElement).value;
    if (this.view().groups.some(({ id }) => id === value)) this.scope.emit(value);
  }

  protected checked(kind: RootType): boolean {
    return this.filters().get(kind.id) ?? !kind.mapHidden;
  }
}
