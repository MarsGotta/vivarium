import { ChangeDetectionStrategy, Component, ElementRef, afterNextRender, computed, inject, input, signal, viewChild } from '@angular/core';
import { KiButton, KiInput, KiOption, KiSelect } from '@kimen/angular';
import { agree, es, fill } from '../../../copy/es';
import type { BranchNode } from '../../../engine/bindings';
import { labelInSentence } from '../../../rules/phrases';
import { pieceCount } from '../../../rules/tree/tree';
import { Notices } from '../../../state/base/notices.store';
import { BranchDialogs, type BranchDialogKind } from '../../../state/tree/branch-dialogs';
import { VersionsStore } from '../../../state/writing/versions.store';
import { TreeStore } from '../../../state/writing/tree.store';
import { EditorSessionStore } from '../../../state/writing/editor-session.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { Waits } from '../../../shared/waits';

/** The three questions a branch asks of the author: its name, whether to archive it, and the name of a version. */
@Component({
  selector: 'vv-branch-dialog',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiInput, KiOption, KiSelect, Waits],
  templateUrl: './branch-dialog.html',
  styleUrls: ['../../../shared/native-dialog.css', './branch-dialog.css'],
})
export class BranchDialog {
  readonly dialog = input.required<BranchDialogKind>();
  private readonly dialogs = inject(BranchDialogs);
  private readonly notices = inject(Notices);
  private readonly history = inject(VersionsStore);
  private readonly tree = inject(TreeStore);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly modal = viewChild.required<ElementRef<HTMLDialogElement>>('modal');
  protected readonly rename = es.branchRename;
  protected readonly archive = es.branchArchive;
  protected readonly remove = es.branchDelete;
  protected readonly typed_ = es.branchType;
  protected readonly types = computed(() => this.openWork.work()?.types ?? []);
  protected readonly chosenType = signal<string | null>(null);
  protected readonly named = es.namedVersion;
  protected readonly edited = signal<string | null>(null);
  protected readonly busy = signal(false);
  protected readonly problem = signal<string | null>(null);

  /** The branch a named version is of: the one in the editor. */
  private readonly open = computed(() => this.session.current());

  protected readonly label = computed(() => {
    const dialog = this.dialog();
    return dialog.kind === 'named' ? this.open()?.label ?? '' : dialog.node.label;
  });
  protected readonly title = computed(() => {
    const dialog = this.dialog();
    if (dialog.kind === 'rename') return fill(this.rename.title, { label: dialog.node.label });
    if (dialog.kind === 'type') return fill(this.typed_.title, { label: dialog.node.label });
    if (dialog.kind === 'archive' || dialog.kind === 'delete') return this.removalTitle(dialog.kind, dialog.node);
    return this.named.title;
  });
  /** What goes with the branch besides its own file: how many pieces it holds, or nothing. */
  protected readonly holds = computed(() => {
    const dialog = this.dialog();
    const count = dialog.kind === 'delete' ? pieceCount(this.openWork.work()?.nodes ?? [], dialog.node) : 0;
    if (count === 0) return null;
    return fill(count === 1 ? this.remove.holds.one : this.remove.holds.many, { count: String(count) });
  });
  protected readonly deleteBody = computed(() => {
    const dialog = this.dialog();
    return dialog.kind === 'delete' ? agree(this.remove.body, dialog.node.level.gender) : '';
  });
  protected readonly initial = computed(() => {
    const dialog = this.dialog();
    if (dialog.kind === 'rename') return dialog.node.title ?? '';
    return dialog.kind === 'named' ? fill(this.named.default, { label: this.label() }) : '';
  });
  protected readonly hint = computed(() => {
    const dialog = this.dialog();
    if (dialog.kind === 'rename') return fill(this.rename.hint, { label: dialog.node.label });
    const level = this.open()?.level;
    return level ? fill(this.named.hint, { article: agree(es.resume.article, level.gender), noun: level.noun }) : '';
  });
  protected readonly value = computed(() => this.edited() ?? this.initial());
  protected readonly canSave = computed(() => {
    const text = this.value().trim();
    const dialog = this.dialog();
    if (dialog.kind === 'rename') return text !== (dialog.node.title ?? '');
    if (dialog.kind === 'type') return dialog.node.status !== 'published' && this.pickedType() !== (dialog.node.typed ? dialog.node.level.id : '');
    return dialog.kind === 'archive' || dialog.kind === 'delete' || text !== '';
  });

  /**
   * Deleting names the branch with the one that holds it, «¿Eliminar 8 · Aida › Parte (IV)?», from every entry point (V10 of
   * the verification review); archiving the branch open in the editor says «¿Archivar la parte (IV)?», as PropEstados draws it.
   */
  private removalTitle(kind: 'archive' | 'delete', node: BranchNode): string {
    const copy = kind === 'archive' ? this.archive : this.remove;
    const parent = this.openWork.work()?.nodes.find((other) => other.id === node.parentId);
    // Deleting names the branch in full from every entry point; archiving keeps the short form for the open one.
    if (!parent || (kind === 'archive' && node.id === this.open()?.id)) {
      const label = node.name ?? labelInSentence(node.label, node.level.noun);
      return fill(copy.title, { article: agree(es.resume.article, node.level.gender), label });
    }
    return fill(copy.titleElsewhere, { place: [parent.label, node.name ?? node.label].join(es.navigator.placeSeparator) });
  }

  constructor() {
    afterNextRender(() => {
      this.modal().nativeElement.showModal();
      const field = this.modal().nativeElement.querySelector('ki-input');
      if (field instanceof HTMLElement) field.focus();
    });
  }

  protected typed(event: Event): void {
    const field = event.target;
    if (field instanceof HTMLElement && 'value' in field && typeof field.value === 'string') {
      this.edited.set(field.value);
      this.problem.set(null);
    }
  }

  protected close(event?: Event): void {
    event?.preventDefault();
    if (!this.busy()) this.dialogs.close();
  }

  protected async confirm(): Promise<void> {
    if (this.busy() || !this.canSave()) return;
    this.busy.set(true);
    this.problem.set(null);
    try {
      const dialog = this.dialog();
      if (dialog.kind === 'rename') await this.saveName(dialog.node.id);
      else if (dialog.kind === 'archive') await this.archiveNode(dialog.node);
      else if (dialog.kind === 'delete') await this.deleteNode(dialog.node);
      else if (dialog.kind === 'type') await this.saveType(dialog.node);
      else await this.saveVersion();
    } finally {
      this.busy.set(false);
    }
  }

  /** The type the select shows: the one chosen, or the one the branch has. */
  protected pickedType(): string {
    const dialog = this.dialog();
    return this.chosenType() ?? (dialog.kind === 'type' && dialog.node.typed ? dialog.node.level.id : '');
  }

  protected chooseType(event: Event): void {
    const field = event.target;
    if (field instanceof HTMLElement && 'value' in field && typeof field.value === 'string') this.chosenType.set(field.value);
  }

  private async saveType(node: BranchNode): Promise<void> {
    if (await this.tree.setBranchType(node.id, this.pickedType() || null)) this.dialogs.close();
    else this.problem.set(this.typed_.failed);
  }

  private async saveName(id: string): Promise<void> {
    const name = this.value().trim();
    if (await this.tree.renameBranch(id, name || null)) this.dialogs.close();
    else this.problem.set(this.rename.failed);
  }

  private async archiveNode(node: BranchNode): Promise<void> {
    if (!await this.tree.archiveBranch(node.id)) {
      this.problem.set(this.archive.failed);
      return;
    }
    this.dialogs.close();
    const label = node.name ?? node.label;
    const text = fill(this.archive.toast, { Label: label, archived: agree(this.archive.archived, node.level.gender) });
    this.notices.say({ text, icon: 'check', action: { label: this.archive.undo, run: () => void this.restore(node.id) } });
  }

  /** «Deshacer» in the notice of a part archived, pressed from wherever she is: a refusal is said there. */
  private async restore(id: string): Promise<void> {
    if (!(await this.tree.restoreBranch(id))) this.notices.say({ text: this.archive.restoreFailed });
  }

  private async deleteNode(node: BranchNode): Promise<void> {
    // The question closes and the notice shows at once; deleting takes a few moments (two versions and the reload). «Recuperar»
    // waits for it, and a refusal says so in the notice's place.
    const deleting = this.tree.deleteBranch(node.id);
    this.dialogs.close();
    const label = node.name ?? node.label;
    const text = fill(this.remove.toast, { Label: label, deleted: agree(this.remove.deleted, node.level.gender) });
    const recover = (): void => void deleting.then((done) => (done ? this.recover(node.id) : undefined));
    this.notices.say({ text, icon: 'check', action: { label: this.remove.recover, run: recover } });
    if (!(await deleting)) this.notices.say({ text: this.remove.failed });
  }

  /** «Recuperar» in the notice after a deletion: a refusal is said, with the same words «Borrados» uses. */
  private async recover(id: string): Promise<void> {
    const outcome = await this.history.recoverDeleted(id);
    if (outcome !== 'done') this.notices.say({ text: outcome === 'taken' ? es.branchDeleted.taken : es.branchDeleted.failed });
  }

  private async saveVersion(): Promise<void> {
    const name = this.value().trim();
    const outcome = await this.history.saveNamedVersion(name);
    if (outcome === 'saved') {
      this.dialogs.close();
      this.notices.say({ text: fill(this.named.saved, { name }), icon: 'check' });
    } else {
      this.problem.set(outcome === 'nameTaken' ? this.named.taken : outcome === 'notKept' ? this.named.notKept : outcome === 'busy' ? this.named.busy : this.named.failed);
    }
  }
}
