import { ChangeDetectionStrategy, Component, type ComponentRef, ElementRef, ViewContainerRef, computed, effect, inject, linkedSignal, resource, signal, untracked, viewChild } from '@angular/core';
import { KiAlert, KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { Block, MentionRow } from '../../engine/bindings';
import { dragsFiles, filesOf } from '../../rules/roots/root-media';
import { Engine } from '../../engine/engine.service';
import { CommentsStore } from '../../state/review/comments.store';
import { InsertMenuStore } from '../../state/shell/insert-menu.store';
import { DrawnViews } from '../documents';
import { CentreStore } from '../../state/shell/centre.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';
import { ProseEditor, type ProseEditorOptions } from '../../editor/prose-editor';
import { RootPropertiesStore } from '../../state/roots/root-properties.store';
import { RootStore } from '../../state/roots/root.store';
import { RootMediaStore } from '../../state/roots/root-media.store';
import { RootPageStore } from '../../state/roots/root-page.store';
import { PropertyPanel } from './page/property-panel';
import { RootProperties } from './page/root-properties';
import { RootLine } from './page/root-line';
import { UnknownTemplate } from './page/unknown-template';
import { UnreadProperties } from './page/unread-properties';
import { RootCover } from './root-cover';
import { RootDecision } from './root-decision';
import { RootHead } from './root-head';
import { RootConnections } from './root-connections';
import { RootAside } from './root-aside';
import { RootMentions } from './root-mentions';
import { RootTogether } from './root-together';
import { FunctionStrip } from './story-checks';
import { RootFill } from './root-fill';
import { RootGallery } from './root-gallery';
import { RootMediaNotice } from './root-media-notice';
import { RootMalformed } from './root-malformed';
import { RootProposals } from './root-proposals';
import { RootProseHint } from './root-prose-hint';
import { Waits } from '../../shared/waits';
import { HeldWrites } from './page/held-writes';

@Component({
  selector: 'vv-root-pane',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [HeldWrites, FunctionStrip, RootCover, RootHead, RootConnections, KiAlert, KiButton, RootAside, RootDecision, RootFill, RootGallery, RootMalformed, RootMediaNotice, RootMentions, RootProposals, RootProseHint, Waits, PropertyPanel, RootLine, RootProperties, UnknownTemplate, UnreadProperties],
  templateUrl: './root-pane.html',
  styleUrl: './root-pane.css',
  host: { '(document:keydown.meta.z)': 'back($event)', '[attr.data-stands-for]': 'standsFor()' },
})
export class RootPane {
  protected readonly roots = inject(RootStore);
  private readonly media = inject(RootMediaStore);
  protected readonly page = inject(RootPageStore);
  protected readonly pageCopy = es.rootPage.properties;
  protected readonly selected = computed(() => this.page.selectedRow() !== null);
  protected readonly unknown = this.page.unknown;
  /** The root that is open and written, not one being made. */
  protected readonly written = computed(() => (this.roots.draft() ? null : this.roots.view()));
  /** The fields of the page serve whichever root is on it: words being dictated belong to that one. */
  protected readonly standsFor = computed(() => this.written()?.summary.id ?? `new ${this.roots.draft()?.id ?? ''} ${this.roots.started()?.group ?? ''}`);
  /** A root just made still reads as new (RaizNueva), until she leaves it. */
  protected readonly fresh = computed(() => this.properties.fresh() !== null && this.properties.fresh() === this.written()?.summary.id);
  /** A relationship, and a root just made, say where they are named only when something is. */
  protected readonly mentioned = computed(() => {
    const named = (!this.relation() && !this.fresh()) || this.renamed() || (this.report.hasValue() && this.report.value().rows.length > 0);
    return named ? this.written() : null;
  });
  private readonly engine = inject(Engine);
  private readonly inserts = inject(InsertMenuStore);
  private readonly drawn = inject(DrawnViews);
  private readonly centre = inject(CentreStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly comments = inject(CommentsStore);
  protected readonly report = resource({
    params: () => {
      const work = this.openWork.id();
      const view = this.roots.view();
      return work && view && !view.summary.malformed
        ? { work, root: view.summary.id, revision: view.revision } : undefined;
    },
    loader: ({ params }) => this.engine.rootMentions(params.work, params.root),
  });
  /** The former names are marked with comments of the reading that sees to continuity, named as the work's kit names it. */
  protected readonly formerDetail = computed(() => {
    const reading = this.comments.groups().find((group) => group.labels.includes('continuidad'));
    return fill(this.copy.formerDetail, { label: reading?.label.toLocaleLowerCase('es') ?? '' });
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
  protected readonly relation = computed(() => Boolean(this.roots.type()?.relation) && !this.roots.draft() && !this.roots.view()?.summary.malformed);
  /**
   * The data sheet at the top of the text is folded away while the card shows its values; the author may unfold it to edit it.
   * One she writes on the open page stays in sight, or it would vanish from under her caret once the save tells of it.
   */
  protected readonly showSheet = linkedSignal<{ id: string | undefined; sheet: boolean | undefined }, boolean>({
    source: () => ({ id: this.roots.view()?.summary.id, sheet: this.roots.view()?.sheet }),
    computation: (now, previous) => previous !== undefined && previous.source.id === now.id && (previous.value || (now.sheet === true && previous.source.sheet === false)),
  });
  // It asks `showSheet` first, sheet or none, so that the page knows there was none before she wrote it.
  protected readonly sheetFolded = computed(() => !this.showSheet() && Boolean(this.roots.view()?.sheet));
  protected readonly sheetLabel = computed(() => (this.showSheet() ? this.copy.hideSheet : this.copy.showSheet));
  /** Files dropped anywhere on the page go to the gallery; the picture, the cover and the gallery take their own. */
  protected readonly dropping = signal(false);
  protected readonly renamed = computed(() => Boolean(this.roots.view()?.summary.formerNames.length));
  protected readonly copy = es.roots;
  /** The connections column stands beside a saved root that is not a relationship: that one has its own two-person page. */
  private readonly properties = inject(RootPropertiesStore);
  /** A root just made still looks new (RaizNueva): nothing stands beside it until she comes back to it. */
  protected readonly rail = computed(() => {
    const view = this.roots.draft() ? null : this.roots.view();
    return view && !view.summary.malformed && !this.roots.type()?.relation && this.properties.fresh() !== view.summary.id ? view : null;
  });
  private readonly prose = viewChild<ElementRef<HTMLElement>>('prose');
  private readonly togetherOutlet = viewChild('togetherOutlet', { read: ViewContainerRef });

  constructor() {
    effect((cleanup) => cleanup(this.clearDropFrame()));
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
        media: this.mediaOptions(),
        drawn: this.drawn.editor,
        insert: this.inserts.options({ document: () => this.roots.view()?.summary.id ?? null, media: () => true }),
        canonRuns: {
          line: (lead, count) => fill(this.copy.canonRun, { lead, scenes: fill(count === 1 ? es.together.sceneOne : es.together.sceneMany, { count: String(count) }) }),
          tip: this.copy.canonRunTip,
          open: () => this.openCanon(),
        },
      });
      editor.load(blocks);
      editor.setEditable(!untracked(this.roots.busy));
      this.roots.attachEditor(editor);
      const together = untracked(() => (this.relation() ? this.placeTogether(editor, blocks) : null));
      cleanup(() => {
        together?.destroy();
        this.roots.detachEditor(editor);
        editor.destroy();
      });
    });
    // What the sheet and the column draw is left out of the text. While it is being read again, the page stays as it is.
    effect(() => {
      const blocks = this.roots.loaded();
      if (!blocks || !this.roots.kept.hasValue()) return;
      const labels = new Set(this.roots.kept.value().map((fact) => fact.label));
      untracked(() => this.roots.showElsewhere(labels));
    });
    effect(() => {
      const busy = this.roots.busy();
      this.roots.setEditable(!busy);
    });
  }

  /** What the text needs to hold pictures, sounds and films: the work, the root's file and how a file is copied in beside it. */
  private mediaOptions(): NonNullable<ProseEditorOptions['media']> {
    const workId = (): string | null => untracked(() => this.openWork.id() ?? null);
    // Read when a block is drawn, which happens inside the effect that holds the editor: not a dependency of it.
    const owner = (): string | null => untracked(() => this.roots.view()?.summary.id ?? null);
    return {
      workId,
      owner,
      allowed: () => true,
      add: (name, bytes) => {
        const document = owner();
        const work = workId();
        if (!document || !work) return Promise.reject(new Error('no root is open'));
        return this.engine.importMedia(work, document, name, bytes);
      },
      attach: (name, bytes) => {
        const document = owner();
        const work = workId();
        if (!document || !work) return Promise.reject(new Error('no root is open'));
        return this.engine.importAttachment(work, document, name, bytes);
      },
    };
  }

  /**
   * A relationship's page (Relacion): its scenes together stand right after its drawing, the first table of its text, and the
   * rest of the text follows. They sit in the editor's page without being part of the text.
   */
  private placeTogether(editor: ProseEditor, blocks: readonly Block[]): ComponentRef<RootTogether> | null {
    const outlet = this.togetherOutlet();
    if (!outlet) return null;
    const together = outlet.createComponent(RootTogether);
    const drawing = blocks.find((block) => block.kind === 'rich' && block.node.type === 'table') ?? blocks[0];
    editor.slots.showAfter(together.location.nativeElement as HTMLElement, drawing?.id ?? null);
    return together;
  }

  /** The canon, with the lines of the open root: where the scenes a run of links in its text names live. */
  private openCanon(): void {
    const summary = this.roots.view()?.summary;
    if (summary) void this.centre.goTo({ kind: 'view', view: 'canon', lines: { root: summary.id, name: summary.name } });
  }

  /** The frame of the drop zone goes away however a drag ends. The picture, the cover and the gallery stop a drop they take, so the
   * page cannot count on seeing it: the window does. Returns what removes the listeners. */
  private clearDropFrame(): () => void {
    const clear = (): void => this.dropping.set(false);
    const leave = (event: DragEvent): void => {
      if (!event.relatedTarget) clear();
    };
    const escape = (event: KeyboardEvent): void => {
      if (event.key === 'Escape') clear();
    };
    window.addEventListener('drop', clear, true);
    window.addEventListener('dragend', clear, true);
    window.addEventListener('dragleave', leave, true);
    window.addEventListener('keydown', escape, true);
    return () => {
      window.removeEventListener('drop', clear, true);
      window.removeEventListener('dragend', clear, true);
      window.removeEventListener('dragleave', leave, true);
      window.removeEventListener('keydown', escape, true);
    };
  }

  protected hover(event: DragEvent): void {
    if (event.defaultPrevented || this.roots.draft() || this.roots.view()?.summary.malformed || !dragsFiles(event.dataTransfer)) return;
    event.preventDefault();
    this.dropping.set(true);
  }

  protected drop(event: DragEvent): void {
    this.dropping.set(false);
    const files = filesOf(event.dataTransfer);
    // A drop the text already took (a picture in it) is not the gallery's too.
    if (event.defaultPrevented || this.roots.draft() || this.roots.view()?.summary.malformed || !files.length) return;
    event.preventDefault();
    void this.media.addToGallery(files);
  }

  protected openComments(row: MentionRow): void {
    const rootId = this.roots.view()?.summary.id;
    if (rootId) void this.comments.openFormerMention(row, rootId);
  }

  protected retry(): void {
    void this.roots.retry();
  }

  /** ⌘Z takes back what the page's notice offers, unless she is writing. */
  protected back(event: Event): void {
    const writing = (event.target as HTMLElement).closest?.('input, textarea, ki-input, ki-textarea, [contenteditable="true"]');
    if (!writing && this.page.takeBackSaid()) event.preventDefault();
  }
}
