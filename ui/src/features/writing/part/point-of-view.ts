import { ChangeDetectionStrategy, Component, computed, inject, resource, signal } from '@angular/core';
import { KiButton, KiIcon, KiOption, KiSelect } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import { Engine } from '../../../engine/engine.service';
import { EditorSessionStore } from '../../../state/writing/editor-session.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { Waits } from '../../../shared/waits';
import { FieldPopover, FieldState } from '../../../shared/field-popover';

/**
 * Who tells the open branch, in its header, and the popover that sets it: a character root, kept in the
 * branch's front matter. A part with none of its own takes its chapter's. Whoever tells it is present
 * in every scene of it.
 */
@Component({
  selector: 'vv-point-of-view',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [FieldPopover, KiButton, KiIcon, KiOption, KiSelect, Waits],
  templateUrl: './point-of-view.html',
  styleUrl: './point-of-view.css',
})
export class PointOfView {
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly engine = inject(Engine);
  protected readonly copy = es.pointOfView;
  protected readonly state = new FieldState(() => this.session.current()?.id);
  protected readonly chosen = signal('');
  private readonly written = signal(0);

  /** What the branch says about who tells it, read again after each change. */
  protected readonly says = resource({
    params: () => {
      const work = this.openWork.id();
      const branch = this.session.current()?.id;
      return work && branch ? { work, branch, written: this.written() } : undefined;
    },
    loader: ({ params }) => this.engine.branchPointOfView(params.work, params.branch),
  });
  /** The characters a branch can be told by. */
  protected readonly characters = resource({
    params: () => this.openWork.id(),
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

  protected toggle(): void {
    if (this.state.open()) {
      this.state.close();
      return;
    }
    this.chosen.set(this.own() ?? '');
    this.state.show();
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
    const saved = await this.state.write(() => this.session.setPointOfView(root));
    if (saved) this.written.update((count) => count + 1);
  }
}
