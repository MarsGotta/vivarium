import { ChangeDetectionStrategy, Component, computed, inject, input, output, resource } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { MentionRow } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { WorkStore } from '../../state/work.store';

@Component({
  selector: 'vv-root-mentions',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon],
  templateUrl: './root-mentions.html',
  styleUrl: './root-mentions.css',
})
export class RootMentions {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  protected readonly copy = es.mentions;
  protected readonly add = es.roots.addAlias;
  readonly rootId = input.required<string>();
  readonly name = input.required<string>();
  readonly aliasEditable = input(false);
  readonly revision = input.required<string>();
  readonly addAlias = output<void>();

  protected readonly report = resource({
    params: () => ({ work: this.work.work()?.id, root: this.rootId(), revision: this.revision() }),
    loader: ({ params }) => params.work ? this.engine.rootMentions(params.work, params.root) : Promise.resolve(null),
  });
  protected readonly empty = computed(() => fill(this.copy.empty, { name: this.name() }));
  protected readonly summary = computed(() => {
    if (!this.report.hasValue()) return '';
    const data = this.report.value();
    if (!data) return '';
    const template = data.ungrouped ? this.copy.mixed : this.copy.summary;
    return fill(data.groups ? template : this.copy.ungrouped, {
      count: String(data.rows.length),
      groups: String(data.groups),
      level: data.groups === 1 ? data.noun : data.plural,
    });
  });

  protected open(event: Event, row: MentionRow): void {
    event.preventDefault();
    void this.work.openMentionBranch(row);
  }
}
