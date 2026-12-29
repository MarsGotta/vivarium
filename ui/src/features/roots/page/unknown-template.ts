import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiAlert, KiButton, KiIcon, KiMenu, KiMenuItem } from '@kimen/angular';
import { es } from '../../../copy/es';
import { Engine } from '../../../engine/engine.service';
import { RootPageStore } from '../../../state/root-page.store';
import { RootStore } from '../../../state/root.store';
import { WorkStore } from '../../../state/work.store';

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
  private readonly roots = inject(RootStore);
  private readonly work = inject(WorkStore);
  private readonly engine = inject(Engine);
  protected readonly copy = es.rootPage.properties;
  protected readonly templates = computed(() => this.page.templates());

  protected async choose(event: Event): Promise<void> {
    const id = (event as CustomEvent<{ value: string }>).detail.value;
    const work = this.work.work()?.id;
    const root = this.page.rootId();
    if (!work || !(await this.roots.flush())) return;
    try {
      await this.engine.changeRootTemplate(work, root, id);
      this.roots.catalogue.reload();
      await this.roots.open(root);
    } catch {
      this.roots.issue.set('save');
    }
  }
}
