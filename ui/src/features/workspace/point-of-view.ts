import { ChangeDetectionStrategy, Component, type ElementRef, afterRenderEffect, computed, inject, linkedSignal, resource, signal, viewChild } from '@angular/core';
import { KiButton, KiIcon, KiOption, KiSelect } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { Engine } from '../../engine/engine.service';
import { WorkStore } from '../../state/work.store';
import { Waits } from '../../shared/waits';

/**
 * Who tells the open branch, in its header, and the popover that sets it: a character root, kept in the
 * branch's front matter. A part with none of its own takes its chapter's. Whoever tells it is present
 * in every scene of it.
 */
@Component({
  selector: 'vv-point-of-view',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiOption, KiSelect, Waits],
  templateUrl: './point-of-view.html',
  styleUrl: './point-of-view.css',
  host: { '(document:keydown.escape)': 'close()' },
})
export class PointOfView {
  private readonly store = inject(WorkStore);
  private readonly engine = inject(Engine);
  protected readonly copy = es.pointOfView;
  protected readonly open = linkedSignal({ source: () => this.store.current()?.id, computation: () => false });
  protected readonly busy = signal(false);
  protected readonly failed = signal(false);
  protected readonly chosen = signal('');
  private readonly written = signal(0);
  private readonly popover = viewChild<ElementRef<HTMLFormElement>>('popover');

  /** What the branch says about who tells it, read again after each change. */
  protected readonly says = resource({
    params: () => {
      const work = this.store.work()?.id;
      const branch = this.store.current()?.id;
      return work && branch ? { work, branch, written: this.written() } : undefined;
    },
    loader: ({ params }) => this.engine.branchPointOfView(params.work, params.branch),
  });
  /** The characters a branch can be told by. */
  protected readonly characters = resource({
    params: () => this.store.work()?.id,
    loader: async ({ params }) => {
      const catalogue = await this.engine.listRoots(params);
      const kinds = new Set(catalogue.types.filter((kind) => kind.relationMember).map((kind) => kind.id));
      return catalogue.roots.filter((root) => kinds.has(root.typeId) && !root.deprecated && !root.malformed);
    },
  });
  protected readonly tells = computed(() => (this.says.hasValue() ? this.says.value().tells : null));
  protected readonly own = computed(() => (this.says.hasValue() ? this.says.value().own : null));
  protected readonly words = computed(() => {
    const tells = this.tells();
    return tells ? fill(this.copy.tells, { name: tells.name }) : this.copy.none;
  });
  protected readonly name = computed(() => {
    const tells = this.tells();
    return fill(this.copy.name, { value: tells ? tells.name : this.copy.nobody });
  });
  protected readonly inherited = computed(() => {
    const tells = this.tells();
    return tells?.inherited ? fill(this.copy.inherited, { name: tells.name }) : null;
  });

  constructor() {
    afterRenderEffect({ write: () => this.popover()?.nativeElement.showPopover() });
  }

  protected toggle(): void {
    if (this.open()) {
      this.close();
      return;
    }
    this.chosen.set(this.own() ?? '');
    this.failed.set(false);
    this.open.set(true);
  }

  protected close(): void {
    if (!this.busy()) this.open.set(false);
  }

  protected pick(event: Event): void {
    this.chosen.set((event.target as HTMLInputElement).value);
  }

  protected save(): Promise<void> {
    return this.write(this.chosen() || null);
  }

  protected clear(): Promise<void> {
    return this.write(null);
  }

  private async write(root: string | null): Promise<void> {
    if (this.busy()) return;
    this.busy.set(true);
    const saved = await this.store.setPointOfView(root);
    this.busy.set(false);
    if (saved) {
      this.written.update((count) => count + 1);
      this.open.set(false);
    } else {
      this.failed.set(true);
    }
  }
}
