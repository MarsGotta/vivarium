import { ChangeDetectionStrategy, Component, computed, inject, resource } from '@angular/core';
import { es } from '../../copy/es';
import { Engine } from '../../engine/engine.service';
import { initials } from '../../rules/connections';
import { RootStore } from '../../state/root.store';
import { WorkStore } from '../../state/work.store';

/** The two people a relationship joins, by a line with its label (PropRelacion): each one opens its own root. */
@Component({
  selector: 'vv-root-relation-head',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <h1 class="sr">{{ roots.view()?.summary?.name }}</h1>
    <div class="joined">
      @if (members(); as pair) {
        <a class="person" href="#" (click)="open($event, pair[0].id)">
          <span class="vv-ini" data-size="lg">{{ initials(pair[0].name) }}</span><span class="name">{{ short(pair[0].name) }}</span>
        </a>
        <div class="line">
          <span class="rule" aria-hidden="true"></span>
          @if (label(); as text) {
            <span class="label">{{ text }}</span>
            <span class="rule" aria-hidden="true"></span>
          }
        </div>
        <a class="person" href="#" (click)="open($event, pair[1].id)">
          <span class="name">{{ short(pair[1].name) }}</span><span class="vv-ini" data-size="lg">{{ initials(pair[1].name) }}</span>
        </a>
      } @else {
        <span class="title">{{ roots.view()?.summary?.name }}</span>
      }
    </div>
  `,
  styleUrl: './root-relation-head.css',
})
export class RootRelationHead {
  protected readonly roots = inject(RootStore);
  private readonly work = inject(WorkStore);
  private readonly engine = inject(Engine);
  protected readonly initials = initials;
  protected readonly copy = es.roots;
  private readonly report = resource({
    params: () => {
      const work = this.work.work()?.id;
      const view = this.roots.view();
      return work && view ? { work, root: view.summary.id, revision: view.revision } : undefined;
    },
    loader: ({ params }) => this.engine.relationScenes(params.work, params.root),
  });
  protected readonly members = computed(() => {
    const [first, second] = this.report.hasValue() ? this.report.value().members : [];
    return first && second ? ([first, second] as const) : null;
  });
  protected readonly label = computed(() => this.roots.view()?.fields.find((row) => row.field.key === 'x-vivarium-label')?.values[0] ?? '');

  /** The first name, as the drawing says «Nora» for Nora Vance. */
  protected short(name: string): string {
    return name.split(/\s+/)[0] ?? name;
  }

  protected open(event: Event, id: string): void {
    event.preventDefault();
    void this.work.openMentionRoot(id);
  }
}
