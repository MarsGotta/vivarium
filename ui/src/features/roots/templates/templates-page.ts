import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { TemplatesStore } from '../../../state/roots/templates.store';
import { es } from '../../../copy/es';
import { TemplateEditor } from './template-editor';
import { TemplateList } from './template-list';

/** Where «Atrás» and ⌘Z reach: the list of templates, or the editor of one (P26). */
@Component({
  selector: 'vv-templates-page',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [TemplateEditor, TemplateList],
  template: `
    @if (!store.loaded()) {
      <p class="vv-meta wait" role="status">{{ copy.loading }}</p>
    } @else if (store.edited()) {
      <vv-template-editor />
    } @else {
      <vv-template-list />
    }
  `,
  styles: `
    :host { display: flex; flex: 1 1 auto; min-height: 0; min-width: 0; background: var(--vv-paper); }
    vv-template-list, vv-template-editor { flex: 1 1 auto; min-width: 0; }
    .wait { padding: 30px 32px; }
  `,
})
export class TemplatesPage {
  protected readonly store = inject(TemplatesStore);
  protected readonly copy = es.templates;
}
