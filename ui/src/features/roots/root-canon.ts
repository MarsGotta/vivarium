import { ChangeDetectionStrategy, Component, computed, inject, input, resource } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { Engine } from '../../engine/engine.service';
import { CentreStore } from '../../state/shell/centre.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';

/** A root's link to its canon lines: shown only when the work's canon has any line it speaks or is spoken to in. */
@Component({
  selector: 'vv-root-canon',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon],
  template: `@if (label(); as text) {
    <ki-button variant="quaternary" size="sm" [attr.title]="copy.hint" (click)="show()"><ki-icon slot="start" name="book-open" />{{ text }}</ki-button>
  }`,
})
export class RootCanon {
  readonly rootId = input.required<string>();
  readonly name = input.required<string>();
  readonly revision = input('');
  private readonly centre = inject(CentreStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly engine = inject(Engine);
  protected readonly copy = es.canon;
  private readonly lines = resource({
    params: () => {
      const work = this.openWork.id();
      return work ? { work, root: this.rootId(), revision: this.revision() } : undefined;
    },
    loader: ({ params }) => this.engine.rootCanon(params.work, params.root),
  });
  protected readonly label = computed(() => {
    const total = this.lines.hasValue() ? this.lines.value().total : 0;
    if (!total) return '';
    return total === 1 ? this.copy.rootLinesOne : fill(this.copy.rootLines, { count: String(total) });
  });

  protected show(): void {
    void this.centre.goTo({ kind: 'view', view: 'canon', lines: { root: this.rootId(), name: this.name() } });
  }
}
