import { ChangeDetectionStrategy, Component, ElementRef, computed, effect, inject, viewChild } from '@angular/core';
import { KiBadge, KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { initials } from '../../rules/connections';
import { EditableTitle } from '../../shared/editable-title';
import { RootStore } from '../../state/root.store';
import { WorkStore } from '../../state/work.store';
import { RootAliases } from './root-aliases';
import { RootCanon } from './root-canon';
import { RootContextChip } from './root-context-chip';
import { RootPicture } from './root-picture';
import { RootRelationHead } from './root-relation-head';

/** The head of a root's page (PropPersonaje): its initials, what it is, its name and its other names; a relationship shows its two people. */
@Component({
  selector: 'vv-root-head',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [EditableTitle, KiBadge, KiButton, RootAliases, RootCanon, RootContextChip, RootPicture, RootRelationHead],
  templateUrl: './root-head.html',
  styleUrl: './root-head.css',
})
export class RootHead {
  protected readonly roots = inject(RootStore);
  private readonly work = inject(WorkStore);
  protected readonly copy = es.roots;
  protected readonly initials = initials;
  private readonly nameInput = viewChild<ElementRef<HTMLInputElement>>('nameInput');
  protected readonly renamed = computed(() => Boolean(this.roots.view()?.summary.formerNames.length));
  protected readonly relation = computed(() => Boolean(this.roots.type()?.relation) && !this.roots.draft() && !this.roots.view()?.summary.malformed);
  /**
   * The avatar goes with a root that is not new and not a relationship (that one has its two people): its picture, a person's initials,
   * or the icon the kind of root asks for (a secret's key). A renamed root shows it once it has a picture.
   */
  protected readonly avatar = computed(() => {
    if (this.roots.draft() || this.relation()) return null;
    return { icon: this.roots.type()?.avatar ?? null, initials: initials(this.roots.view()?.summary.name ?? '') };
  });
  /**
   * The other names stand beside the title; a relationship's two people take the whole line (PropRelacion), so its names go under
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
  /** A new root and a renamed one say their type as an eyebrow (RaizNueva, RaizRenombrar), where a root's page says it quietly (Raiz). */
  protected readonly templated = computed(() => Boolean(this.roots.draft()) || this.renamed());
  protected readonly eyebrow = computed(() => {
    const type = this.roots.type()?.label ?? this.roots.view()?.summary.typeId;
    if (!type) return this.copy.noType;
    if (this.renamed()) return type;
    return this.roots.draft() ? fill(this.copy.template, { type, kit: this.roots.kitName() }) : type;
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
    if (!summary) return false;
    let renamed = false;
    try {
      await this.work.enterRoots(async () => {
        await this.roots.rename(summary, name);
        renamed = true;
      });
    } catch {
      return false;
    }
    return renamed;
  };

  protected async create(event: Event): Promise<void> {
    event.preventDefault();
    await this.roots.create();
  }

  protected reactivate(id: string, revision: string): void {
    void this.work.enterRoots(() => this.roots.reactivate({ id, revision }));
  }
}
