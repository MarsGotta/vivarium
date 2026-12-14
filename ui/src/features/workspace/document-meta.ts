import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { KiIcon, KiIconButton, KiTooltip } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { DocumentKind } from '../../engine/bindings';
import { writtenDay } from '../../rules/dates';
import { DOCUMENT_ICONS } from './navigator-places';

/**
 * What stands above and under the title of a document of the work (Semilla, Tono, Escaleta, Dónde estamos), as PropDocumento
 * draws it: where it belongs with a «?» that says what it is, and when it was last written with who reads it. A document is no
 * branch: no state, no reading time, no point of view, no planned date.
 */
@Component({
  selector: 'vv-document-eyebrow',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiIconButton, KiTooltip],
  template: `
    <ki-icon [name]="icon()" aria-hidden="true" />{{ eyebrow() }}
    <ki-tooltip [label]="help()" placement="bottom">
      <ki-icon-button variant="quaternary" size="xs" [label]="helpLabel()"><ki-icon name="circle-help" /></ki-icon-button>
    </ki-tooltip>
  `,
  host: { class: 'vv-doc-eyebrow' },
})
export class DocumentEyebrow {
  readonly kind = input.required<DocumentKind>();
  protected readonly icon = computed(() => DOCUMENT_ICONS[this.kind()]);
  protected readonly eyebrow = computed(() => es.documentPage.eyebrow[this.kind()]);
  protected readonly help = computed(() => es.documentPage.help[this.kind()]);
  protected readonly helpLabel = computed(() => es.documentPage.helpLabel[this.kind()]);
}

@Component({
  selector: 'vv-document-meta',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `{{ line() }}`,
  styles: `
    :host {
      font-size: 12px;
      color: var(--vv-ink-3);
    }
  `,
})
export class DocumentMeta {
  readonly kind = input.required<DocumentKind>();
  /** When the file last changed, in seconds since 1970. */
  readonly modified = input.required<number>();
  /** The moment the day is told from, in seconds. */
  readonly now = input(Math.floor(Date.now() / 1000));
  protected readonly line = computed(() => {
    const day = fill(es.documentPage.updated, { date: writtenDay(this.modified(), this.now()) });
    return `${day} · ${es.documentPage.reader[this.kind()]}`;
  });
}
