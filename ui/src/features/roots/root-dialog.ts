import { ChangeDetectionStrategy, Component, ElementRef, afterNextRender, computed, inject, input, signal, viewChild } from '@angular/core';
import { KiButton, KiInput, KiOption, KiSelect } from '@kimen/angular';
import { discoveries } from '../../copy/discoveries';
import { es, fill } from '../../copy/es';
import type { RootSummary } from '../../engine/bindings';
import { Notices } from '../../state/base/notices.store';
import { type RootDialog } from '../../state/roots/root.store';
import { RootStore } from '../../state/roots/root.store';
import { RootCatalogueStore } from '../../state/roots/root-catalogue.store';
import { WorkStore } from '../../state/writing/work.store';
import { VersionsStore } from '../../state/writing/versions.store';
import { EngineWritesStore } from '../../state/writing/engine-writes.store';
import { Waits } from '../../shared/waits';

/** The two small dialogs of the roots: «Nueva relación» and «Marcar como obsoleta…». */
@Component({
  selector: 'vv-root-dialog',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiInput, KiOption, KiSelect, Waits],
  templateUrl: './root-dialog.html',
  styleUrls: ['../../shared/native-dialog.css', './root-dialog.css'],
})
export class RootDialogs {
  readonly dialog = input.required<RootDialog>();
  private readonly work = inject(WorkStore);
  private readonly history = inject(VersionsStore);
  private readonly writes = inject(EngineWritesStore);
  private readonly rootStore = inject(RootStore);
  private readonly rootList = inject(RootCatalogueStore);
  private readonly notices = inject(Notices);
  private readonly roots = this.rootStore;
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
    const catalogue = this.rootList.catalogue.hasValue() ? this.rootList.catalogue.value() : null;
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
    const catalogue = this.rootList.catalogue.hasValue() ? this.rootList.catalogue.value() : null;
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
    if (!this.busy()) this.roots.closeDialog();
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
      this.roots.closeDialog();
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
    const removed = await this.writes.removeRoot(dialog.root).catch(() => false);
    this.busy.set(false);
    if (!removed) return this.failed.set('failed');
    this.roots.closeDialog();
    const recover = { label: this.removal.recover, run: () => void this.recover(dialog.root.id) };
    this.notices.say({ text: fill(this.removal.done, { name: dialog.root.name }), icon: 'check', action: recover });
  }

  /** «Recuperar» in the notice after a deletion: a refusal is said, with the same words «Borrados» uses. */
  private async recover(id: string): Promise<void> {
    const outcome = await this.history.recoverDeleted(id);
    if (outcome !== 'done') this.notices.say({ text: outcome === 'taken' ? es.branchDeleted.taken : es.branchDeleted.failed });
  }

  /** «Deshacer» in the notice of a root marked obsolete: it comes back. It is pressed from wherever she is, so a refusal is said there. */
  private async reactivate(root: RootSummary): Promise<void> {
    const back = await this.work.enterRoots(() => this.roots.reactivate(root)).catch(() => false);
    if (!back) this.notices.say({ text: discoveries.undoFailed });
  }

  protected async retire(): Promise<void> {
    const dialog = this.dialog();
    if (dialog.kind !== 'obsolete' || this.busy()) return;
    this.busy.set(true);
    this.failed.set(null);
    const takeBack = (): void => void this.reactivate(dialog.root);
    const retired = await this.work.enterRoots(() => this.roots.deprecate(dialog.root, this.replacement() || null, takeBack)).catch(() => false);
    this.busy.set(false);
    if (retired) this.roots.closeDialog();
    else this.failed.set('failed');
  }
}
