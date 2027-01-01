import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { KiIcon, KiMenu, KiMenuItem } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import { RootPageStore } from '../../../state/roots/root-page.store';
import { TemplateActions } from '../../../state/roots/template-actions';

/** The name of the template above the title: a button once something can be done with it. */
@Component({
  selector: 'vv-template-name',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiMenu, KiMenuItem],
  template: `
    <button type="button" id="vv-template-name" class="vv-plain name" aria-haspopup="menu">{{ label() }}<ki-icon name="chevron-down" /></button>
    <ki-menu anchor="vv-template-name" [label]="label()" (ki-select)="chose($event)">
      @if (actions.edit() && page.template()) {
        <ki-menu-item value="edit">{{ editLabel() }}</ki-menu-item>
      }
      @if (actions.change()) {
        <ki-menu-item value="change">{{ copy.changeTemplate }}</ki-menu-item>
      }
    </ki-menu>
  `,
  styles: `
    :host { display: inline-flex; font-size: calc(12px * var(--vv-text-scale, 1)); color: var(--vv-ink-3); }
    .name { display: inline-flex; align-items: center; gap: 4px; min-height: 24px; padding: 0 6px; margin-left: -6px; border-radius: 6px; color: inherit; }
    .name:hover { background: var(--vv-sunk); }
    ki-icon { width: 12px; height: 12px; }
  `,
})
export class TemplateName {
  readonly fallback = input('');
  protected readonly page = inject(RootPageStore);
  protected readonly actions = inject(TemplateActions);
  protected readonly copy = es.rootPage.properties;
  protected readonly label = computed(() => (this.page.unknown() ? this.copy.blank : this.page.template()?.title ?? this.fallback()));
  protected readonly editLabel = computed(() => fill(this.copy.editTemplate, { template: this.page.template()?.title ?? '' }));

  protected chose(event: Event): void {
    const value = (event as CustomEvent<{ value: string }>).detail.value;
    if (value === 'edit') this.actions.edit()?.(this.page.template()?.id ?? '');
    else this.actions.change()?.(this.page.rootId());
  }
}
