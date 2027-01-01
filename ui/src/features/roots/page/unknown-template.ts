import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiAlert, KiButton, KiIcon, KiMenu, KiMenuItem } from '@kimen/angular';
import { es } from '../../../copy/es';
import { RootPageStore } from '../../../state/roots/root-page.store';

/** A root with no template the work has opens as blank and says so, without calling it an error (E147). */
@Component({
  selector: 'vv-unknown-template',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiAlert, KiButton, KiIcon, KiMenu, KiMenuItem],
  template: `
    <ki-alert tone="info" [heading]="copy.unknownTemplate">
      <ki-button slot="actions" id="vv-choose-template" variant="secondary" size="sm">{{ copy.chooseTemplate }}</ki-button>
    </ki-alert>
    <ki-menu anchor="vv-choose-template" [label]="copy.chooseTemplate" (ki-select)="choose($event)">
      @for (one of templates(); track one.id) {
        <ki-menu-item [value]="one.id"><ki-icon slot="start" [name]="one.icon" />{{ one.title }}</ki-menu-item>
      }
    </ki-menu>
  `,
})
export class UnknownTemplate {
  private readonly page = inject(RootPageStore);
  protected readonly copy = es.rootPage.properties;
  protected readonly templates = computed(() => this.page.templates());

  protected choose(event: Event): Promise<void> {
    return this.page.chooseTemplate((event as CustomEvent<{ value: string }>).detail.value);
  }
}
