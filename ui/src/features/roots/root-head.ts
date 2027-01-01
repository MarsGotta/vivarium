import { ChangeDetectionStrategy, Component, ElementRef, computed, effect, inject, viewChild } from '@angular/core';
import { KiBadge, KiButton, KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import { initials } from '../../rules/names';
import { EditableTitle } from '../../shared/editable-title';
import { RootStore } from '../../state/roots/root.store';
import { NewRootStore } from '../../state/roots/new-root.store';
import { WorkStore } from '../../state/writing/work.store';
import { RootAliases } from './root-aliases';
import { RootCanon } from './root-canon';
import { kindIcon } from '../../rules/roots/root-page';
import { TemplateName } from './page/template-name';
import { RootContextChip } from './root-context-chip';
import { RootPicture } from './root-picture';
import { RootRelationHead } from './root-relation-head';

/** The head of a root's page (Raiz): its initials, what it is, its name and its other names; a relationship shows its two people. */
@Component({
  selector: 'vv-root-head',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [EditableTitle, KiBadge, KiButton, KiIcon, RootAliases, RootCanon, RootContextChip, RootPicture, RootRelationHead, TemplateName],
  templateUrl: './root-head.html',
  styleUrl: './root-head.css',
})
export class RootHead {
  protected readonly roots = inject(RootStore);
  protected readonly form = inject(NewRootStore);
  private readonly work = inject(WorkStore);
  protected readonly copy = es.roots;
  private readonly nameInput = viewChild<ElementRef<HTMLInputElement>>('nameInput');
  protected readonly renamed = computed(() => Boolean(this.roots.view()?.summary.formerNames.length));
  protected readonly relation = computed(() => Boolean(this.roots.type()?.relation) && !this.roots.draft() && !this.roots.view()?.summary.malformed);
  /**
   * The avatar goes with every root but a relationship (that one has its two people): its picture, a person's initials, or the
   * icon of its kind (a place's pin, a secret's key). A new root shows the icon of the kind it is being made as.
   */
  protected readonly avatar = computed(() => {
    if (this.relation()) return null;
    const draft = Boolean(this.roots.draft());
    return { draft, icon: this.avatarIcon(), initials: initials(draft ? this.form.name() : this.roots.view()?.summary.name ?? '') };
  });
  /** A person shows their initials; every other kind of root shows its own icon, or the one it asks for. */
  private readonly avatarIcon = computed(() => kindIcon(this.roots.type()));
  /**
   * The other names stand beside the title; a relationship's two people take the whole line (Relacion), so its names go under
   * them, and only when it has some or the author is adding one.
   */
  private readonly joined = computed(() => this.relation() && !this.renamed());
  protected readonly aliasesHere = computed(() => !this.roots.draft() && !this.joined());
  protected readonly aliasesBelow = computed(() => this.joined()
    && (this.roots.displayedAliases().length > 0 || this.roots.aliasRequest() !== null));
  protected readonly actionsFor = computed(() => {
    const summary = this.roots.draft() ? null : this.roots.view()?.summary;
    return summary ? { id: summary.id, name: summary.name } : null;
  });
  /** The name of the kind of root while its template is not read yet. */
  protected readonly eyebrow = computed(() => {
    const type = this.roots.type()?.label ?? this.roots.view()?.summary.typeId;
    if (!type) return this.copy.noType;
    return type;
  });
  protected readonly badge = computed(() => {
    if (this.roots.draft()) return this.copy.draft;
    const status = this.roots.view()?.status;
    if (status === 'stable') return this.copy.firm;
    if (status === 'draft') return this.copy.draft;
    if (status === 'deprecated') return this.copy.deprecated;
    return status || null;
  });
  protected readonly firm = computed(() => this.badge() === this.copy.firm);

  constructor() {
    effect(() => this.nameInput()?.nativeElement.focus());
  }

  /** The tree's own «Renombrar» for a root: the same call, from the title of its page. */
  protected readonly renameRoot = async (name: string): Promise<boolean> => {
    const summary = this.roots.view()?.summary;
    return summary ? this.work.enterRoots(() => this.roots.rename(summary, name)).catch(() => false) : false;
  };

  /** Escape in the name of a new root: its form is let go and the text comes back. */
  protected cancel(): void {
    void this.work.backToText(() => this.form.cancelDraft());
  }

  protected async create(event: Event): Promise<void> {
    event.preventDefault();
    await this.form.create();
  }

  protected reactivate(id: string, revision: string): void {
    void this.work.enterRoots(() => this.roots.reactivate({ id, revision }));
  }
}
