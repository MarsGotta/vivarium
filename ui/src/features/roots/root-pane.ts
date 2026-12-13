import { ChangeDetectionStrategy, Component, ElementRef, computed, effect, inject, resource, untracked, viewChild } from '@angular/core';
import { KiAlert, KiBadge, KiButton, KiIcon, KiIconButton, KiTooltip } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { MentionRow } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { CommentsStore } from '../../state/comments.store';
import { WorkStore } from '../../state/work.store';
import { ProseEditor } from '../../editor/prose-editor';
import { EditableTitle } from '../../shared/editable-title';
import { RootStore } from '../../state/root.store';
import { RootDecision } from './root-decision';
import { RootFields } from './root-fields';
import { RootAside } from './root-aside';
import { RootMentions } from './root-mentions';
import { RootTogether } from './root-together';
import { ChatStore } from '../../state/chat.store';
import { RootCanon } from './root-canon';
import { RootContextChip } from './root-context-chip';
import { FunctionStrip } from '../story';
import { RootFill } from './root-fill';
import { RootMalformed } from './root-malformed';
import { RootProposals } from './root-proposals';
import { RootProseHint } from './root-prose-hint';
import { RootRetired } from './root-retired';

@Component({
  selector: 'vv-root-pane',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [EditableTitle, FunctionStrip, KiAlert, KiBadge, KiButton, KiIcon, KiIconButton, KiTooltip, RootAside, RootCanon, RootContextChip, RootDecision, RootFields, RootFill, RootMalformed, RootMentions, RootProposals, RootTogether, RootProseHint, RootRetired],
  templateUrl: './root-pane.html',
  styleUrl: './root-pane.css',
})
export class RootPane {
  protected readonly roots = inject(RootStore);
  private readonly engine = inject(Engine);
  protected readonly work = inject(WorkStore);
  protected readonly chat = inject(ChatStore);
  private readonly comments = inject(CommentsStore);
  protected readonly report = resource({
    params: () => {
      const work = this.work.work()?.id;
      const view = this.roots.view();
      return work && view && !view.summary.malformed
        ? { work, root: view.summary.id, revision: view.revision } : undefined;
    },
    loader: ({ params }) => this.engine.rootMentions(params.work, params.root),
  });
  protected readonly formerMentions = computed(() => {
    const rows = this.report.hasValue() ? this.report.value().rows : [];
    return (this.roots.view()?.summary.formerNames ?? []).flatMap((name) => {
      const matches = rows.filter((row) => row.formerName === name);
      const first = matches[0];
      if (!first) return [];
      const count = String(matches.length);
      const single = matches.length === 1;
      return [{ name, first, heading: fill(single ? this.copy.formerWarningOne : this.copy.formerWarning, { name, count }),
        action: fill(single ? this.copy.formerReviewOne : this.copy.formerReview, { count }) }];
    });
  });
  protected readonly actionsFor = computed(() => {
    const summary = this.roots.draft() ? null : this.roots.view()?.summary;
    return summary ? { id: summary.id, name: summary.name } : null;
  });
  protected readonly renamed = computed(() => Boolean(this.roots.view()?.summary.formerNames.length));
  protected readonly copy = es.roots;
  protected readonly kit = computed(() => this.roots.kitName());
  private readonly prose = viewChild<ElementRef<HTMLElement>>('prose');
  private readonly nameInput = viewChild<ElementRef<HTMLInputElement>>('nameInput');
  protected readonly eyebrow = computed(() => {
    const type = this.roots.type()?.label ?? this.roots.view()?.summary.typeId;
    if (!type) return this.copy.noType;
    if (this.renamed()) return type;
    return this.roots.draft() ? fill(this.copy.template, { type, kit: this.kit() }) : fill(this.copy.type, { type });
  });
  protected readonly badge = computed(() => {
    if (this.roots.draft()) return this.copy.draft;
    const status = this.roots.view()?.status;
    if (status === 'stable') return this.copy.firm;
    if (status === 'draft') return this.copy.draft;
    if (status === 'deprecated') return this.copy.deprecated;
    return status || null;
  });

  constructor() {
    effect((cleanup) => {
      const element = this.prose()?.nativeElement;
      const blocks = this.roots.loaded();
      if (!element || !blocks) return;
      const editor = new ProseEditor({
        element,
        label: this.copy.prose,
        placeholder: untracked(this.roots.type)?.proseHint ?? es.editor.placeholder,
        onEdit: () => this.roots.changeProse(),
        // A root's free text takes no comments yet: comments are anchored to branches.
        onSelection: () => undefined,
        onComment: () => undefined,
      });
      editor.load(blocks);
      editor.setEditable(!untracked(this.roots.busy));
      this.roots.editor = editor;
      cleanup(() => {
        if (this.roots.editor === editor) this.roots.editor = null;
        editor.destroy();
      });
    });
    effect(() => {
      const busy = this.roots.busy();
      this.roots.editor?.setEditable(!busy);
    });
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

  protected openComments(row: MentionRow): void {
    const rootId = this.roots.view()?.summary.id;
    if (rootId) void this.comments.openFormerMention(row, rootId);
  }

  protected reactivate(id: string, revision: string): void {
    void this.work.enterRoots(() => this.roots.reactivate({ id, revision }));
  }

  protected retry(): void {
    void this.roots.flush();
  }
}
