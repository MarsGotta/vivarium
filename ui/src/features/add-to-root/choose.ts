import { ChangeDetectionStrategy, Component, computed, input, linkedSignal, output, signal } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { addToRoot as copy } from '../../copy/add-to-root';
import { fill } from '../../copy/es';
import { Focus } from './focus';
import type { AdditionOptions, AdditionRoot, RootType } from '../../engine/bindings';
import { matching } from '../../rules/add-to-root';
import type { OpenAddition } from '../../state/add-to-root.store';

interface Group {
  readonly label: string;
  readonly rows: readonly { readonly root: AdditionRoot; readonly at: number; readonly icon: string; readonly type: string }[];
}

/** Step 1: the search, the roots mentioned near the sentence and the last used; a name with no root makes one. */
@Component({
  selector: 'vv-choose-step',
  host: { '(keydown)': 'key($event)' },
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [Focus, KiIcon],
  templateUrl: './choose.html',
  styleUrl: './choose.css',
})
export class ChooseStep {
  readonly request = input.required<OpenAddition>();
  readonly options = input.required<AdditionOptions>();
  readonly types = input.required<readonly RootType[]>();
  readonly chosen = output<AdditionRoot>();
  /** Make a new root, with the name she wrote when she wrote one. */
  readonly create = output<string>();
  protected readonly copy = copy;
  protected readonly query = signal('');

  private readonly lists = computed<{ label: string; roots: readonly AdditionRoot[] }[]>(() => {
    const { roots, near, recent } = this.options();
    const query = this.query().trim();
    if (query) return [{ label: '', roots: matching(roots, query) }];
    const of = (ids: readonly string[]) => ids.flatMap((id) => roots.filter((root) => root.id === id));
    const nearby = of(near);
    const used = of(recent).filter((root) => !near.includes(root.id));
    // With nothing near and nothing used yet, every root is offered.
    if (!nearby.length && !used.length) return [{ label: '', roots }];
    return [{ label: this.request().image ? copy.nearImage : copy.near, roots: nearby }, { label: copy.recent, roots: used }];
  });
  protected readonly groups = computed<Group[]>(() => {
    let at = 0;
    return this.lists().filter((list) => list.roots.length).map((list) => ({
      label: list.label,
      rows: list.roots.map((root) => {
        const kind = this.types().find((type) => type.id === root.typeId);
        return { root, at: at++, icon: kind?.icon ?? 'file-text', type: kind?.label ?? '' };
      }),
    }));
  });
  private readonly flat = computed(() => this.groups().flatMap((group) => group.rows.map((row) => row.root)));
  /** The row the keys are on; one past the last is «Crear…». */
  protected readonly active = linkedSignal({ source: this.query, computation: () => 0 });
  protected readonly last = computed(() => this.flat().length);
  protected readonly createLabel = computed(() => {
    const query = this.query().trim();
    return query && !this.flat().length ? fill(copy.createNamed, { name: query }) : copy.createNew;
  });

  protected type(event: Event): void {
    this.query.set((event.target as HTMLInputElement).value);
  }

  protected make(): void {
    this.create.emit(this.query().trim());
  }

  private enter(): void {
    const root = this.flat()[this.active()];
    if (root) this.chosen.emit(root);
    else this.make();
  }

  protected key(event: KeyboardEvent): void {
    const step = event.key === 'ArrowDown' ? 1 : event.key === 'ArrowUp' ? -1 : 0;
    if (step) {
      event.preventDefault();
      this.active.update((at) => Math.min(this.last(), Math.max(0, at + step)));
      return;
    }
    if (event.key !== 'Enter') return;
    event.preventDefault();
    if (event.metaKey) this.make();
    else this.enter();
  }
}
