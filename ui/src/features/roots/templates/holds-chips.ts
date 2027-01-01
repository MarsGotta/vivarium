import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es } from '../../../copy/es';
import { KINDS, type Kind, kindOf } from '../../../rules/roots/properties';

/** «Qué guarda»: the kinds a property can hold, with what the chosen one says and does. */
@Component({
  selector: 'vv-holds-chips',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  template: `
    <span class="vv-ar-lab">{{ label }}</span>
    <div class="kinds" role="group" [attr.aria-label]="label">
      @for (kind of kinds; track kind.id) {
        <button type="button" class="vv-chip" [attr.aria-pressed]="holds() === kind.id" (click)="picked.emit(kind.id)"><ki-icon [name]="kind.icon" />{{ kind.label }}</button>
      }
    </div>
    @if (info(); as told) {
      <p class="vv-meta">{{ told.says }} {{ told.does }}</p>
    }
  `,
  styles: `
    :host { display: block; }
    .kinds { display: flex; flex-wrap: wrap; gap: 6px; }
    button { min-height: 28px; }
    p { margin: 8px 0 0; line-height: 18px; }
  `,
})
export class HoldsChips {
  readonly holds = input.required<string>();
  readonly picked = output<Kind>();
  protected readonly label = es.rootPage.properties.holds;
  protected readonly kinds = KINDS.map((id) => ({ id, ...es.rootPage.kinds[id] }));
  protected readonly info = computed(() => {
    const kind = kindOf(this.holds());
    return kind ? es.rootPage.kinds[kind] : null;
  });
}
