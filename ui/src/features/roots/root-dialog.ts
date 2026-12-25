import { ChangeDetectionStrategy, Component, ElementRef, afterNextRender, computed, inject, input, signal, viewChild } from '@angular/core';
import { KiButton, KiInput, KiOption, KiSelect } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { RootSummary } from '../../engine/bindings';
import { BranchDialogs } from '../../state/branch-dialogs';
import { type RootDialog } from '../../state/root.store';
import { WorkStore } from '../../state/work.store';
import { Waits } from '../../shared/waits';

/** The two small dialogs of the roots: «Nueva relación» and «Marcar como obsoleta…». */
@Component({
  selector: 'vv-root-dialog',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiInput, KiOption, KiSelect, Waits],
  templateUrl: './root-dialog.html',
  styleUrl: './root-dialog.css',
})
export class RootDialogs {
  readonly dialog = input.required<RootDialog>();
  private readonly work = inject(WorkStore);
  private readonly notices = inject(BranchDialogs);
  private readonly roots = this.work.roots;
  private readonly modal = viewChild.required<ElementRef<HTMLDialogElement>>('modal');
  protected readonly relation = es.roots.relation;
  protected readonly obsolete = es.roots.obsoleteDialog;
  protected readonly removal = es.roots.deleteDialog;
  protected readonly cancel = es.roots.cancelRecord;
  protected readonly media = es.rootMedia;
  protected readonly first = signal<string | null | undefined>(undefined);
  protected readonly second = signal<string | null>(null);
  protected readonly label = signal('');
  protected readonly replacement = signal('');
  protected readonly busy = signal(false);
  protected readonly failed = signal<'failed' | 'same' | null>(null);

  /** The roots a relation can join, the ones the kit says can be joined and that are still live. */
  protected readonly members = computed<RootSummary[]>(() => {
    const catalogue = this.roots.catalogue.hasValue() ? this.roots.catalogue.value() : null;
    if (!catalogue) return [];
    const kinds = new Set(catalogue.types.filter((kind) => kind.relationMember).map((kind) => kind.id));
    return catalogue.roots.filter((root) => !root.malformed && !root.deprecated && kinds.has(root.typeId));
  });
  protected readonly firstId = computed(() => {
    const chosen = this.first();
    const dialog = this.dialog();
    return chosen === undefined ? (dialog.kind === 'relation' ? dialog.first : null) : chosen;
  });
  protected readonly canCreate = computed(() => Boolean(this.firstId() && this.second() && this.firstId() !== this.second()));
  protected readonly title = computed(() => {
    const dialog = this.dialog();
    if (dialog.kind === 'delete') return fill(this.removal.title, { name: dialog.root.name });
    return dialog.kind === 'obsolete' ? fill(this.obsolete.title, { name: dialog.root.name }) : this.relation.title;
  });
  /** The roots that can take the place of the one being retired: any other live root of its type. */
  protected readonly substitutes = computed<RootSummary[]>(() => {
    const dialog = this.dialog();
    if (dialog.kind !== 'obsolete') return [];
    const catalogue = this.roots.catalogue.hasValue() ? this.roots.catalogue.value() : null;
    return (catalogue?.roots ?? []).filter((root) => root.id !== dialog.root.id && root.typeId === dialog.root.typeId && !root.malformed && !root.deprecated);
  });

  constructor() {
    afterNextRender(() => this.modal().nativeElement.showModal());
  }

  protected value(event: Event): string {
    return (event.currentTarget as HTMLSelectElement).value;
  }

  protected typed(event: Event): void {
    const field = event.target;
    if (field instanceof HTMLElement && 'value' in field && typeof field.value === 'string') this.label.set(field.value);
  }

  protected close(event?: Event): void {
    event?.preventDefault();
    if (!this.busy()) this.roots.dialog.set(null);
  }

  protected async createRelation(): Promise<void> {
    const dialog = this.dialog();
    const first = this.firstId();
    const second = this.second();
    if (dialog.kind !== 'relation' || !first || !second || this.busy()) return;
    if (first === second) {
      this.failed.set('same');
      return;
    }
    this.busy.set(true);
    this.failed.set(null);
    try {
      const made = await this.roots.createRelation(first, second, this.label());
      this.roots.dialog.set(null);
      if (dialog.open || made.existing) await this.work.openMentionRoot(made.view.summary.id);
    } catch {
      this.failed.set('failed');
    } finally {
      this.busy.set(false);
    }
  }

  protected async remove(): Promise<void> {
    const dialog = this.dialog();
    if (dialog.kind !== 'delete' || this.busy()) return;
    this.busy.set(true);
    this.failed.set(null);
    try {
      await this.work.enterRoots(() => this.roots.remove(dialog.root));
      this.roots.dialog.set(null);
      this.notices.say(fill(this.removal.done, { name: dialog.root.name }), this.removal.recover, () => void this.recover(dialog.root.id));
    } catch {
      this.failed.set('failed');
    } finally {
      this.busy.set(false);
    }
  }

  /** «Recuperar» in the notice after a deletion: a refusal is said, with the same words «Borrados» uses. */
  private async recover(id: string): Promise<void> {
    const outcome = await this.work.recoverDeleted(id);
    if (outcome !== 'done') this.notices.say(outcome === 'taken' ? es.branchDeleted.taken : es.branchDeleted.failed);
  }

  protected async retire(): Promise<void> {
    const dialog = this.dialog();
    if (dialog.kind !== 'obsolete' || this.busy()) return;
    this.busy.set(true);
    this.failed.set(null);
    try {
      await this.work.enterRoots(() => this.roots.deprecate(dialog.root, this.replacement() || null));
      this.roots.dialog.set(null);
    } catch {
      this.failed.set('failed');
    } finally {
      this.busy.set(false);
    }
  }
}
