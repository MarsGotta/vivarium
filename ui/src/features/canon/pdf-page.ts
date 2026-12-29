import { ChangeDetectionStrategy, Component, computed, inject, input, resource } from '@angular/core';
import { es, fill } from '../../copy/es';
import { Engine } from '../../engine/engine.service';

/** One page of a PDF, drawn by macOS, over the words read from it. */
@Component({
  selector: 'vv-pdf-page',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `@if (drawn.hasValue()) { <img [src]="drawn.value()" [alt]="alt()" /> }`,
  styles: ':host { display: block; } img { display: block; width: 100%; max-width: 480px; margin-bottom: var(--vv-s3); border: 1px solid var(--vv-line); background: #fff; }',
})
export class PdfPage {
  readonly workId = input.required<string>();
  readonly document = input.required<string>();
  readonly page = input.required<number>();
  readonly pages = input.required<number | null>();
  private readonly engine = inject(Engine);
  protected readonly alt = computed(() => fill(es.material.pageAlt, { page: String(this.page()), pages: String(this.pages()) }));
  protected readonly drawn = resource({
    params: () => (this.page() ? { work: this.workId(), document: this.document(), page: this.page() } : undefined),
    loader: ({ params }) => this.engine.materialPage(params.work, params.document, params.page),
  });
}
