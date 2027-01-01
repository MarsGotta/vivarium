import { ChangeDetectionStrategy, Component, computed, inject, model } from '@angular/core';
import { KiRadio, KiRadioGroup } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import { RootPageStore } from '../../../state/roots/root-page.store';

export type Where = 'here' | 'template';

/** Where a new property goes: only this root, or its template, where the others have it empty and out of sight (E136). */
@Component({
  selector: 'vv-add-where',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiRadio, KiRadioGroup],
  template: `
    <ki-radio-group [label]="copy.where" [value]="where()" (change)="placed($event)">
      <ki-radio value="here">{{ onlyHere() }}</ki-radio>
      @if (template(); as name) {
        <ki-radio value="template">{{ name }}</ki-radio>
      }
    </ki-radio-group>
    @if (note(); as said) {
      <p class="vv-meta">{{ said }}</p>
    }
  `,
  styles: `ki-radio { --ki-radio-label-font-size: var(--vv-text-ui); --ki-radio-label-line-height: 20px; }`,
})
export class AddWhere {
  readonly where = model<Where>('here');
  private readonly page = inject(RootPageStore);
  protected readonly copy = es.rootPage.properties;
  protected readonly onlyHere = computed(() => fill(this.copy.onlyHere, { name: this.page.shortName() }));
  protected readonly template = computed(() => {
    const title = this.page.template()?.title;
    return title ? fill(this.copy.inTemplate, { template: title }) : null;
  });
  protected readonly note = computed(() => {
    if (this.where() !== 'template') return null;
    const type = this.page.template()?.id;
    const count = this.page.catalogue().filter((root) => root.typeId === type && root.id !== this.page.rootId()).length;
    return fill(this.copy.inTemplateOthers, { count: String(count) });
  });

  protected placed(event: Event): void {
    this.where.set((event.target as HTMLElement & { value?: string }).value === 'template' ? 'template' : 'here');
  }
}
