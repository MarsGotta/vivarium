import {
  ChangeDetectionStrategy,
  Component,
  type ComponentRef,
  ViewContainerRef,
  DestroyRef,
  ElementRef,
  Injector,
  Renderer2,
  afterNextRender,
  computed,
  effect,
  inject,
  input,
  output,
  signal,
  untracked,
  viewChild,
} from '@angular/core';
import { OutlineStructureView, DocumentPlace, viewDrawsHead, DrawnViews } from '../../documents';
import { BlockMoveStore } from '../../../state/writing/block-move.store';
import { OutlineViewsStore } from '../../../state/documents/outline-views.store';
import { DocumentViewsStore, modeKey } from '../../../state/documents/document-views.store';
import type { BranchStatus, Preparation } from '../../../engine/bindings';
import { Engine } from '../../../engine/engine.service';
import { VoiceMarked } from '../../voice';
import { VoiceStore } from '../../../state/voice/voice.store';
import { es, fill } from '../../../copy/es';
import { repeatsTitle, sameTitle } from '../../../rules/titles';
import { shortWeekday } from '../../../rules/dates';
import { ProseEditor, type ProseEditorOptions } from '../../../editor/prose-editor';
import { badgeWord, emptyTreeBody } from '../../../rules/phrases';
import { AddToRoot } from '../../../state/roots/add-to-root.store';
import { ChatStore } from '../../../state/team/chat.store';
import { PreparationStore } from '../../../state/writing/preparation.store';
import { CommentsStore } from '../../../state/review/comments.store';
import { DraftStore } from '../../../state/writing/draft.store';
import { EditorBridge } from '../../../state/writing/editor-bridge';
import { EditorRequests } from '../../../state/writing/editor-requests';
import { InsertMenuStore } from '../../../state/shell/insert-menu.store';
import { ListenStore } from '../../../state/language/listen.store';
import { NormStore } from '../../../state/language/norm.store';
import { ShellActions } from '../../../state/shell/shell-actions';
import { SceneStore } from '../../../state/writing/scenes.store';
import { PracticeStore } from '../../../state/voice/practice.store';
import { SpellingStore } from '../../../state/language/spelling.store';
import { TextMenuStore } from '../../../state/language/text-menu.store';
import { VersionsStore } from '../../../state/writing/versions.store';
import { TreeStore } from '../../../state/writing/tree.store';
import { EditorSessionStore, type Reading } from '../../../state/writing/editor-session.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { ResumeStore } from '../../../state/writing/resume.store';
import { CommentBox, SecondReadingCard } from '../../review';
import { DraftCard } from '../draft/draft-card';
import { DraftLimit } from '../draft/draft-limit';
import { Drafting, EmptyBranch, EmptyTree } from './editor-states';
import { SelectionBar, type SelectionBarState } from '../../../shared/selection-bar';
import { ListenPlayer } from './listen-player';
import { MentionController } from './mention-controller';
import { OutlineHint } from './outline-hint';
import { OutlineLinks } from './outline-links';
import { MentionOverlay } from './mention-overlay';
import { DocumentEyebrow } from '../part/document-meta';
import { CoverDrop } from '../part/cover-drop';
import { PartCover } from '../part/part-cover';
import { EditorActions } from './editor-actions';
import { PartMeta } from '../part/part-meta';
import { EditorTop } from './editor-top';
import { PrepareBar } from '../prepare/prepare-bar';
import { LockNotice } from './lock-notice';
import { ScenePopover } from './scene-popover';
import { EditableTitle } from '../../../shared/editable-title';
import { ResumeSection } from './resume-section';
import { Notices } from '../../../state/base/notices.store';
import { VersionReader } from '../versions/version-reader';

/** Preparar is for a part still being written: an approved, scheduled or published part shows no card. */
function finished(status: BranchStatus | null | undefined): boolean {
  return status === 'approved' || status === 'scheduled' || status === 'published';
}

/**
 * The editor: the branch's title and status above its prose, which is edited in place, and above
 * them what opening the work offers to pick up, while it does. While the author reads a version of
 * the branch, a bar and the version's prose cover the editor, which keeps everything it holds.
 */
@Component({
  selector: 'vv-editor-pane',
  changeDetection: ChangeDetectionStrategy.OnPush,
  providers: [MentionController, OutlineLinks, EditorRequests],
  imports: [VoiceMarked, EditableTitle, DocumentEyebrow, CommentBox, DraftLimit, EditorActions, EditorTop, Drafting, EmptyBranch, EmptyTree, SelectionBar, ListenPlayer, MentionOverlay, LockNotice, SecondReadingCard, PartMeta, PrepareBar, ScenePopover, ResumeSection, VersionReader, OutlineStructureView, OutlineHint, CoverDrop, PartCover, DocumentPlace],
  templateUrl: './editor-pane.html',
  styleUrl: './editor-pane.css',
  host: {
    '(document:keydown)': 'listenShortcut($event)',
    '(document:keydown.escape)': 'mentions.close()',
    '(document:pointerdown)': 'closeMentionOutside($event)',
  },
})
export class EditorPane {
  readonly focusedMode = input(false);
  readonly focusRequested = output();
  private readonly engine = inject(Engine);
  private readonly addToRoot = inject(AddToRoot);
  private readonly preparation = signal<{ branchId: string; context: Preparation } | null>(null);
  /** A document of the work opens without the Preparar card (P5): it is no part to prepare. */
  private readonly preparable = computed(() => this.documentKind() === null && !this.listening() && !this.resuming());
  protected readonly prepareContext = computed(() => {
    const current = this.preparation();
    const shown = current?.branchId === this.view()?.id && this.preparable() && !finished(this.view()?.status);
    return shown ? current?.context ?? null : null;
  });

  private readonly history = inject(VersionsStore);
  private readonly tree = inject(TreeStore);
  private readonly resume = inject(ResumeStore);
  protected readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly prepared = inject(PreparationStore);
  private readonly comments = inject(CommentsStore);
  private readonly norm = inject(NormStore);
  private readonly spelling = inject(SpellingStore);
  private readonly practice = inject(PracticeStore);
  private readonly textMenu = inject(TextMenuStore);
  protected readonly drafts = inject(DraftStore);
  protected readonly scenes = inject(SceneStore);
  private readonly moves = inject(BlockMoveStore);
  private readonly draftOutlet = viewChild.required('draftOutlet', { read: ViewContainerRef });
  private draftCard: ComponentRef<DraftCard> | null = null;
  private readonly proseRevision = signal(0);
  protected readonly mentions = inject(MentionController);
  private readonly outline = inject(OutlineLinks);
  protected readonly listen = inject(ListenStore);
  private readonly bridge = inject(EditorBridge);
  private readonly injector = inject(Injector);
  private readonly renderer = inject(Renderer2);
  private readonly destroy = inject(DestroyRef);
  private readonly shell = inject(ShellActions);
  private readonly inserts = inject(InsertMenuStore);
  private readonly drawn = inject(DrawnViews);
  private readonly host = viewChild.required<ElementRef<HTMLElement>>('host');
  private readonly pane = viewChild.required<ElementRef<HTMLElement>>('pane');
  private readonly scroller = viewChild.required<ElementRef<HTMLElement>>('scroller');
  private readonly player = viewChild.required('player', { read: ElementRef<HTMLElement> });
  protected readonly listenCopy = es.listen;
  protected readonly editorCopy = es.editor;
  protected readonly emptyBody = computed(() => emptyTreeBody(this.openWork.work()?.types ?? []));
  private readonly voice = inject(VoiceStore);
  private readonly notices = inject(Notices);
  protected readonly chat = inject(ChatStore);
  private readonly selection = signal<Omit<SelectionBarState, 'ask'> | null>(null);
  private prose: ProseEditor | null = null;
  private readonly editorReady = signal(false);
  private readonly mentionSerial = signal(0);
  private readonly requests = inject(EditorRequests);

  protected readonly view = this.session.current;
  protected readonly resuming = computed(() => this.resume.offered() !== null);
  protected readonly reading = this.session.reading;
  protected readonly editorBusy = this.session.editorBusy;
  protected readonly listening = computed(() => this.listen.session() !== null);
  protected readonly showMentionOverlay = computed(() => !this.focusedMode() && !this.reading() && !this.listening());
  protected readonly canListen = computed(() => Boolean(this.view()?.publishable && !this.reading() && this.listen.voice()));
  /** The row above the title: where the branch sits, and the two actions on it. The resume has none (Retomar.dc.html). */
  protected readonly showTop = computed(() => Boolean(this.view() && !this.reading() && !this.focusedMode() && !this.resuming()));
  /** A work with no branch at all: EstadosEditor's «Árbol vacío». */
  protected readonly emptyTree = computed(() => {
    const work = this.openWork.work();
    return Boolean(work && work.nodes.length === 0 && !this.view() && !this.reading());
  });
  private readonly direction = signal<{ branchId: string; text: string } | null>(null);
  /** An empty branch offers to ask for a draft, with what the outline says it has to move: EstadosEditor's «Rama vacía». */
  private readonly editorFree = computed(() => Boolean(this.view() && this.editorReady() && this.prose) &&
    !this.focusedMode() && !this.reading() && !this.listening() && !this.resuming());
  private readonly offersDraft = computed(() => {
    this.session.editSerial();
    this.session.loaded();
    if (!this.editorFree() || this.vista() !== null || this.view()?.status === 'published' || this.session.locked()) return false;
    return !this.drafts.active() && this.drafts.canRequest() && !this.prose?.texts().some((text) => text.trim());
  });
  protected readonly emptyBranch = computed(() => {
    if (!this.offersDraft()) return null;
    const known = this.direction();
    return { direction: known && known.branchId === this.view()?.id ? known.text : '', text: this.prose?.dom() ?? null };
  });
  protected readonly showActions = computed(() => Boolean(this.view() && !this.listening() && !this.reading() && !this.focusedMode()));
  /** The document's own first heading says the title already: the page title above it would say it twice. */
  protected readonly titleInText = computed(() => {
    this.session.editSerial();
    this.session.loaded();
    const label = this.view()?.label;
    return this.documentKind() === null && this.editorReady() && label !== undefined && sameTitle(this.prose?.firstHeading() ?? null, label);
  });
  /**
   * A document of the work whose text opens with its own title («# Escaleta», «# Tono de …»): the template keeps its eyebrow,
   * its title and the line under it, in that order, and the text's heading is not shown a second time.
   */
  protected readonly repeatedTitle = computed(() => {
    this.session.editSerial();
    this.session.loaded();
    const label = this.view()?.label;
    return this.documentKind() !== null && this.editorReady() && label !== undefined && repeatsTitle(this.prose?.firstHeading() ?? null, label);
  });
  /** Which document of the work is open (Semilla, Tono, Escaleta, Dónde estamos), or none when it is a branch. */
  protected readonly documentKind = computed(() => {
    const id = this.view()?.id;
    return this.openWork.work()?.documents.find((document) => document.id === id)?.kind ?? null;
  });
  private readonly documentViews = inject(DocumentViewsStore);
  /** The key the open document's Vista or Texto is kept under, when a document of the work is open. */
  private readonly documentKey = computed(() => {
    const work = this.openWork.work();
    const id = this.view()?.id;
    return work && id && this.documentKind() !== null ? modeKey(work.id, id) : null;
  });
  /** Vista or Texto for the open document of the work (P19): Vista until the author chooses Texto, kept while the app runs. */
  private readonly documentMode = computed(() => {
    const key = this.documentKey();
    return key ? this.documentViews.mode(key) : null;
  });
  /** The document whose Vista stands in place of the editor, or null while the text is shown. */
  protected readonly vista = computed(() => (this.documentMode() === 'view' && !this.reading() && !this.listening() ? this.documentKind() : null));
  private readonly outlineViews = inject(OutlineViewsStore);
  /** The Escaleta's Tablero takes the whole pane (DocEscaletaTablero); its Recorrido the board's wider column (DocEscaleta). */
  protected readonly outlineLayout = computed(() => {
    const work = this.openWork.work();
    if (this.vista() !== 'outline' || !work) return null;
    return this.outlineViews.mode(work.id);
  });
  /** Whether the Vista draws its own head, so that the editor's heading steps aside. */
  protected readonly headAside = computed(() => {
    const kind = this.vista();
    return kind !== null && viewDrawsHead(kind);
  });
  /** The caption above the part while it is read aloud, which draws no actions. */
  protected readonly listeningTop = computed(() => this.showTop() && this.listening());
  /** The two actions of the page, at the far side of the title: not while it is read aloud. */
  protected readonly actionsShown = computed(() => this.showTop() && !this.listening() && this.documentKind() === null);
  /** What a part adds to the line under its title waits while it is read aloud and while the resume shows. */
  protected readonly chipsHidden = computed(() => this.listening() || this.resuming());
  protected readonly publishHidden = computed(() => !this.view()?.publishable || this.chipsHidden());
  protected readonly showHeading = computed(() => this.focusedMode() ? null : this.view());
  /** The title the author gave the open branch: what the field starts with. A document of the work has no branch row, and no title to change. */
  private readonly row = computed(() => this.openWork.work()?.nodes.find((node) => node.id === this.view()?.id) ?? null);
  /** A tree of another species heads a text with its name alone: its number is in the crumbs and the tree. */
  protected readonly narrative = this.openWork.narrative;
  protected readonly ownTitle = computed(() => this.row()?.title ?? '');
  protected readonly canRename = computed(() => this.row() !== null && !this.listening() && !this.reading());
  /** The tree's own «Renombrar»: the same store call, so the tree, the trail and the tabs follow at once. */
  protected readonly renameTitle = (title: string): Promise<boolean> => {
    const id = this.row()?.id;
    // An empty title gives the branch its type's own name back, as the tree's «Renombrar» with an empty field does.
    return id ? this.tree.renameBranch(id, title === '' ? null : title) : Promise.resolve(false);
  };
  protected readonly listenError = computed(() => this.focusedMode() ? null : this.listen.error());
  protected readonly listenErrorText = computed(() => {
    const error = this.listenError();
    if (!error) return null;
    return error === 'settings' ? this.listenCopy.settingsError : this.listenCopy.playbackError;
  });
  protected readonly readingNote = computed(() => {
    const issue = this.reading()?.issue;
    return issue ? this.words(issue) : this.copy.note;
  });
  protected readonly generatingHere = computed(() => this.drafts.generating() === this.view()?.id);
  protected readonly visibleSelection = computed(() => {
    const point = this.selection();
    // The card that keeps the words stands where the bar did.
    if (!point || this.reading() || this.focusedMode() || this.vista() !== null || this.addToRoot.request()) return null;
    if (this.textMenu.open() || point.away) return null;
    const listen = point.listen && this.canListen();
    const ask = point.comment && !this.chat.noAi();
    // Any selection can be kept in a root, so the bar always has something to offer.
    return { ...point, listen, ask };
  });
  protected readonly canStart = computed(() => {
    this.session.editSerial();
    return this.editorReady() && this.canListen() && Boolean(this.prose?.listening.hasText());
  });
  protected readonly listenTrail = computed(() => {
    const trail = this.view()?.trail.slice(0, -1).join(es.titleBar.crumbSeparator);
    return trail ? fill(this.listenCopy.trail, { trail }) : this.listenCopy.branch;
  });
  protected readonly readingTime = computed(() =>
    fill(this.listenCopy.readingTime, { minutes: String(this.session.readingMinutes() ?? 1) }),
  );
  protected readonly copy = es.versions;
  /** Whether the part has any text, with what she is typing. */
  protected readonly written = computed(() => {
    this.session.editSerial();
    this.session.loaded();
    return this.editorReady() && Boolean(this.prose?.listening.hasText());
  });
  protected readonly badge = computed(() => {
    const view = this.view();
    return view && !this.session.isNote() ? badgeWord(view.status, view.level) : null;
  });
  /** The day a published part came out, said short («dom 13 dic»), or '' when it has none; null while it is not published. */
  protected readonly publishedDay = computed(() => {
    const view = this.session.current();
    if (view?.status !== 'published') return null;
    return view.publishedOn ? shortWeekday(view.publishedOn) : '';
  });
  /** «Aprobada» and «Programada» say what they are with a «?»: the state between the draft and what is published. */
  protected readonly badgeExplained = computed(() => {
    const status = this.view()?.status;
    return status === 'approved' || status === 'scheduled';
  });

  constructor() {
    // «Escuchar la parte» of the macOS menu starts what ⌥⌘L starts.
    const released = this.shell.register('listen', () => this.startListen(false), () => this.canStart() && !this.focusedMode() && !this.session.conflict());
    this.destroy.onDestroy(released);
    // «Nueva escena» of the bar's «⋯»: an action of the text, offered while a part of the tree is in the editor.
    this.destroy.onDestroy(this.shell.register('scene', () => void this.newScene(), () => this.canScene() && !this.session.editorBusy()));
    afterNextRender(() => this.start());
    effect(() => {
      if (this.reading() || this.session.conflict()) untracked(() => this.listen.stop());
    });
    // Approved and published text cannot be typed into until the author unlocks it, nor any while an operation holds it.
    effect(() => {
      const writable = this.session.writable();
      if (this.editorReady()) untracked(() => this.prose?.setEditable(writable));
    });
    this.followDirection();
    this.followListening();
    this.followDraft();
    this.trackSpelling();
    this.followMentions();
    this.followOutlineLinks();
    this.followPreparation();
    this.requests.follow(this.editorReady, () => this.vista() !== null);
    this.destroy.onDestroy(() => this.stop());
  }

  /**
   * While the text is read aloud the pane's text scrolls inside the player's box; when the reading ends or is stopped the pane
   * itself scrolls again. The block at the top of the player's box is kept at the same height in the pane, so that the text
   * stays where the reading was and does not go back to the top of the part.
   */
  private followListening(): void {
    let was = false;
    effect(() => {
      const now = this.listening();
      const left = was && !now;
      was = now;
      if (left) untracked(() => this.keepReadingPlace());
    });
  }

  private keepReadingPlace(): void {
    const scroller = this.scroller().nativeElement;
    const pane = this.pane().nativeElement;
    const top = scroller.getBoundingClientRect().top;
    const anchor = Array.from(pane.querySelectorAll<HTMLElement>('.ProseMirror > *')).find((block) => block.getBoundingClientRect().bottom > top + 1);
    if (!anchor) return;
    const offset = anchor.getBoundingClientRect().top - top;
    afterNextRender(() => {
      const shown = pane.getBoundingClientRect().top;
      pane.scrollTop += anchor.getBoundingClientRect().top - shown - offset;
    }, { injector: this.injector });
  }

  private followDraft(): void {
    effect(() => {
      const active = this.drafts.active();
      const snapshot = this.drafts.through();
      const cursor = snapshot?.cursor ?? null;
      this.session.loaded();
      if (!this.editorReady() || !this.prose) return;
      untracked(() => {
        if (active) {
          this.draftCard ??= this.draftOutlet().createComponent(DraftCard);
          this.prose?.slots.showDraft(this.draftCard.location.nativeElement as HTMLElement, cursor, snapshot?.stale);
        } else {
          this.prose?.slots.showDraft(null, null);
          this.draftCard?.destroy();
          this.draftCard = null;
        }
      });
    });
  }

  private followDirection(): void {
    effect((onCleanup) => {
      const view = this.view();
      const work = this.openWork.work();
      if (!view || !work || !this.offersDraft()) return;
      let active = true;
      onCleanup(() => { active = false; });
      void this.engine.draftDirection(work.id, view.id).then((text) => {
        if (active) this.direction.set({ branchId: view.id, text: text.trim() });
      }).catch(() => undefined);
    });
  }

  private followPreparation(): void {
    effect(() => this.prepared.context.set(this.prepareContext()));
    this.destroy.onDestroy(() => this.prepared.context.set(null));
    effect((onCleanup) => {
      const current = this.view();
      const work = this.openWork.work();
      this.session.savedSerial();
      this.mentions.rulesRevision();
      if (!current || !work || current.status === 'published') return;
      let active = true;
      onCleanup(() => { active = false; });
      void this.engine.branchPreparation(work.id, current.id).then((context) => {
        if (active) this.preparation.set(context ? { branchId: current.id, context } : null);
      }).catch(() => undefined);
    });
  }

  private followMentions(): void {
    effect(() => {
      const loaded = this.session.loaded();
      const work = this.openWork.work();
      this.mentionSerial();
      if (!this.editorReady() || !this.prose || !work || !loaded) return;
      const editor = this.prose;
      untracked(() => this.mentions.update(editor, work.id, loaded));
    });
  }

  /** Whether the document in the editor is the work's Escaleta, which shows the work below its own text. */
  protected readonly outlineOpen = computed(() => {
    const open = this.view()?.id;
    const outline = this.openWork.work()?.documents.find((document) => document.kind === 'outline');
    // P19: in its Vista the Escaleta draws the work as its Recorrido and its Tablero; «La obra, rama a rama» stays under its Texto.
    return Boolean(open && outline?.id === open && this.vista() === null && !this.focusedMode() && !this.reading() && !this.resuming() && !this.listening());
  });

  private followOutlineLinks(): void {
    effect(() => {
      const loaded = this.session.loaded();
      const work = this.openWork.work();
      this.mentionSerial();
      const enabled = this.outlineOpen();
      if (!this.editorReady() || !this.prose || !work || !loaded) return;
      const editor = this.prose;
      untracked(() => this.outline.update(editor, work.id, loaded, enabled));
    });
  }

  protected closeMentionOutside(event: PointerEvent): void {
    if (!(event.target instanceof Element)) return;
    if (event.target.closest('vv-mention-overlay, [data-mention]')) return;
    this.mentions.close();
  }

  protected back(): void {
    this.history.backToNow();
  }

  protected recover(): void {
    void this.history.recover();
  }

  /** What says why the version being read cannot be read or recovered. */
  protected words(issue: NonNullable<Reading['issue']>): string {
    return issue === 'unreadable' ? this.copy.unreadable : this.copy.notRestored;
  }

  /** What the editor asks of the scenes: open one, take a break away, start one and undo or redo one. */
  private sceneHooks(): Pick<ProseEditorOptions, 'scene' | 'removeScene' | 'hasScenes' | 'sceneHistory'> {
    return {
      scene: (blockId, anchor) => {
        if (!this.focusedMode() && !this.listening()) this.scenes.openFor(blockId, anchor.getBoundingClientRect());
      },
      removeScene: (blockId) => {
        if (!this.session.editorBusy()) void this.scenes.removeBreak(blockId);
      },
      hasScenes: () => this.session.loaded()?.view.level.hasScenes === true,
      sceneHistory: (redo, depth) => {
        if (this.session.editorBusy() || !this.scenes.hasHistory(redo, depth)) return false;
        void this.scenes.travel(redo);
        return true;
      },
    };
  }

  /** What the blocks' handle asks of this screen: why the text cannot be moved, and whether Esc is used already. */
  private blockHooks(): NonNullable<ProseEditorOptions['blocks']> {
    return {
      lockedWhy: () => (this.session.locked() ? es.blocks.protectedLine : null),
      // Esc leaves focus mode or closes the mention card: it selects no block then.
      escapeBusy: () => this.focusedMode() || this.mentions.target() !== null,
      addToRoot: (selection) => void this.addToRoot.open(selection),
      // A block dragged onto another part or document of the navigator: the engine writes both files in one step or none.
      across: {
        accepts: (to) => to !== this.view()?.id && !this.session.locked() && !this.listening() && !this.focusedMode(),
        move: (to, ids) => void this.moves.move(to, ids),
      },
    };
  }

  private start(): void {
    this.prose = new ProseEditor({
      element: this.host().nativeElement,
      label: es.editor.label,
      placeholder: es.editor.placeholder,
      onEdit: () => this.session.edited(),
      mentionsChanged: () => this.mentionSerial.update((serial) => serial + 1),
      onSelection: () => this.selectionMoved(),
      spelling: {
        edited: (loaded) => {
          if (loaded) this.spelling.reset();
          else this.spelling.invalidate();
          this.proseRevision.update((revision) => revision + 1);
        },
      },
      // With only the text on screen, the menu of the right button keeps to what every text has.
      plain: () => this.focusedMode(),
      rootsAt: (mark) => this.mentions.choices(mark),
      listen: {
        reset: () => this.listen.stop(),
        edited: () => this.listen.edited(),
        jump: (position, offset) => this.listen.jump(position, offset),
        viewport: () => ({
          scroller: this.scroller().nativeElement,
          player: this.player().nativeElement.firstElementChild,
        }),
      },
      ...this.sceneHooks(),
      insert: this.insertOptions(),
      part: () => this.isPart(),
      textOnly: () => this.openWork.work()?.textOnly ?? true,
      dash: () => this.isPart() && this.inserts.dash(),
      media: this.mediaOptions(),
      drawn: this.drawn.editor,
      blocks: this.blockHooks(),
      onComment: (id) => {
        if (this.focusedMode() || this.listening()) return;
        this.norm.close();
        this.comments.select(id);
      },
    });
    this.listenForMentions();
    this.followWidth();
    this.bridge.editor = this.prose;
    const loaded = this.session.loaded();
    if (loaded) this.prose.load(loaded.view.blocks, loaded.view.level.verse);
    this.prose.comments.show(this.comments.cards() ?? [], this.comments.active());
    this.editorReady.set(true);
  }

  private selectionMoved(): void {
    this.positionSelection();
    this.bridge.selected.set(Boolean(this.prose?.selection.forReview()));
    if (this.prose) this.outline.caret(this.prose, this.pane().nativeElement);
  }

  /** The columns beside the text widen and narrow it, and its lines move under the bar. */
  private followWidth(): void {
    const observer = new ResizeObserver(() => this.moved());
    observer.observe(this.pane().nativeElement);
    this.destroy.onDestroy(() => observer.disconnect());
  }

  private listenForMentions(): void {
    effect(() => {
      if (this.mentions.failed()) untracked(() => this.notify(es.mentions.dismissFailed));
    }, { injector: this.injector });
    const host = this.host().nativeElement;
    const listen = (event: string, handler: (event: Event) => void): void => {
      this.destroy.onDestroy(this.renderer.listen(host, event, (detail: Event) => {
        if (!this.focusedMode()) handler(detail);
      }));
    };
    listen('mouseover', (event) => {
      this.mentions.show(event);
      this.outline.over(event, this.pane().nativeElement);
    });
    listen('mouseout', () => {
      this.mentions.leave();
      this.outline.out();
    });
    listen('focusin', (event) => this.mentions.show(event));
    listen('focusout', () => this.mentions.leave());
    listen('click', (event) => {
      if (this.listening() || (this.outlineOpen() && event instanceof MouseEvent && this.outline.open(event))) return;
      this.mentions.open(event);
    });
    listen('keydown', (event) => {
      if (event instanceof KeyboardEvent && event.metaKey && event.key === 'Enter' && this.prose && this.outline.openAtCaret(this.prose)) event.preventDefault();
    });
  }

  protected createFirstBranch(): void {
    void this.tree.optionsAround().then((options) => {
      const first = options[0];
      if (first) void this.tree.addBranch(first);
    });
  }

  /** Opens the chat with the request in the composer. Nothing is sent: the author does that. */
  protected askOutline(): void {
    if (!this.chat.connection.connected()) return;
    this.chat.suggest(this.editorCopy.outlinePrompt);
    this.comments.showTab('chat');
  }

  protected mark(name: 'bold' | 'italic'): void {
    this.prose?.writing.toggleMark(name);
  }

  /** Whether the text in the editor is a branch of the tree and not a document of the work. */
  private isPart(): boolean {
    return untracked(() => this.documentKind() === null);
  }

  /** The menu that inserts a block (P20), with what only this screen can do: a scene, a comment and a draft where the caret is. */
  private insertOptions(): NonNullable<ProseEditorOptions['insert']> {
    return this.inserts.options({
      document: () => this.view()?.id ?? null,
      part: () => this.isPart(),
      media: () => true,
      scene: { run: () => void this.newScene(), can: () => this.canScene() && this.view()?.level.hasScenes === true },
      comment: () => this.comment(),
      draft: { run: () => this.drafts.openRequest(), can: () => this.isPart() && this.drafts.canRequest() },
    });
  }

  /**
   * What the text needs for pictures, sounds and films: a file is copied in beside the document that is open.
   */
  private mediaOptions(): NonNullable<ProseEditorOptions['media']> {
    // Read when a block is drawn, which can happen inside an effect that loads the editor: never a dependency of it.
    const owner = (): string | null => untracked(() => this.view()?.id ?? null);
    return {
      workId: () => untracked(() => this.openWork.id() ?? null),
      owner,
      allowed: () => owner() !== null,
      add: (name, bytes) => {
        const document = owner();
        const work = this.openWork.id();
        if (!document || !work) return Promise.reject(new Error('no document is open'));
        return this.engine.importMedia(work, document, name, bytes);
      },
      attach: (name, bytes) => {
        const document = owner();
        const work = this.openWork.id();
        if (!document || !work) return Promise.reject(new Error('no document is open'));
        return this.engine.importAttachment(work, document, name, bytes);
      },
    };
  }

  protected comment(): void {
    const selection = this.prose?.comments.selection();
    if (!selection) return;
    this.listen.stop();
    this.norm.close();
    this.comments.begin(selection.quote, selection.ranges);
    this.selection.set(null);
  }

  protected ask(): void {
    const selection = this.prose?.comments.selection();
    if (!selection || this.chat.noAi()) return;
    this.listen.stop();
    this.norm.close();
    this.chat.ask(selection.quote, this.prose?.selection.tidyQuoted(selection.ranges) ?? selection.ranges);
    this.selection.set(null);
  }

  /** «Añadir a una raíz» of the selection bar: nothing in the text changes, so a protected part takes it too. */
  protected keepInRoot(): void {
    const selection = this.prose?.selection.forRoot();
    if (!selection) return;
    this.listen.stop();
    this.selection.set(null);
    void this.addToRoot.open(selection);
  }

  protected async markVoice(): Promise<void> {
    const selection = this.prose?.comments.selection();
    const work = this.openWork.work();
    const view = this.view();
    if (!selection || !work || !view) return;
    this.selection.set(null);
    await this.voice.mark(work.id, view.id, selection);
  }

  /** Whether a scene can be started in the part in the editor: it is a branch of the tree. */
  protected readonly canScene = computed(() => this.showActions() && this.view()?.level.id !== 'document' && !this.session.conflict() && !this.session.locked());

  /** «Nueva escena»: the text after the paragraph where the cursor is becomes a new scene. */
  private async newScene(): Promise<void> {
    const block = this.prose?.scenes.caretBlockId() ?? null;
    if (!block) {
      this.notify(es.scenes.noCursor);
      return;
    }
    // A scene break stands right after this block already: a second one would touch it.
    if (this.prose?.scenes.breakFollowsCaret()) return;
    if (!(await this.scenes.start(block)) && !this.session.conflict()) this.notify(es.scenes.failed);
  }

  /** Says what could not be done. */
  private notify(text: string): void {
    this.notices.say({ text });
  }

  protected startListen(selectionOnly: boolean): void {
    const prose = this.prose;
    if (!prose || !this.canListen() || this.session.editorBusy()) return;
    // The text moves from the pane's scroll to the player's, which starts at the top: a selection is kept where the author sees it.
    const seen = selectionOnly ? prose.selection.point()?.top : undefined;
    this.selection.set(null);
    void this.listen.begin(prose, selectionOnly).then(() => {
      if (seen !== undefined) afterNextRender(() => this.keepSelectionInView(prose, seen), { injector: this.injector });
    });
  }

  /** A card grew or shrank over the text: while she writes in it, the line she is on stays where it was on the screen. */
  protected keepLine(by: number): void {
    afterNextRender(() => this.moved(), { injector: this.injector });
    // Where the engine of the page holds what is on screen by itself, moving it again would be the jump.
    if (CSS.supports('overflow-anchor', 'auto')) return;
    if (this.host().nativeElement.contains(document.activeElement)) this.pane().nativeElement.scrollTop += by;
  }

  /** Scrolls the player's text so the selection the reading started on is as far down the screen as it was. */
  private keepSelectionInView(prose: ProseEditor, seen: number): void {
    const now = prose.selection.point()?.top;
    if (!this.listening() || now === undefined) return;
    this.scroller().nativeElement.scrollTop += now - seen;
  }

  /**
   * Cmd+Z and Cmd+Shift+Z outside any text field, such as right after the scene button was pressed: they
   * undo or redo the last scene started, as the editor's own history does when the cursor is in the text.
   */
  private sceneShortcut(event: KeyboardEvent): boolean {
    const history = sceneHistoryKey(event);
    if (!history || this.session.editorBusy()) return false;
    if (this.scenes.hasHistory(history.redo, this.prose?.undoDepth() ?? 0)) {
      event.preventDefault();
      void this.scenes.travel(history.redo);
      return true;
    }
    if (!this.textHistoryFollows() || !this.prose?.stepHistory(history.redo)) return false;
    event.preventDefault();
    return true;
  }

  /**
   * Whether nothing is focused but this pane or the window's bar (the «⋯» that started a scene was just used), so that undo
   * and redo are for the text's own history.
   */
  private textHistoryFollows(): boolean {
    const active = document.activeElement;
    const inBar = active instanceof Element && active.closest('header.bar') !== null;
    return !this.focusedMode() && !this.listening() && (active === document.body || inBar || this.pane().nativeElement.contains(active));
  }

  protected listenShortcut(event: KeyboardEvent): void {
    if (this.sceneShortcut(event)) return;
    if (this.focusedMode() || !isListenShortcut(event)) return;
    if (!this.canStart() || this.pane().nativeElement.closest('[inert]') || this.session.conflict()) return;
    event.preventDefault();
    this.startListen(false);
  }

  /** A press inside the text ends the resume view, and the click that placed the cursor stays as it was. */
  protected pressedIn(event: PointerEvent): void {
    if (event.target instanceof Element && event.target.closest('.vv-prose')) this.resume.end();
  }

  /** The text moved under the bar: by its scroll, or by the width its column has now. */
  protected moved(): void {
    if (this.selection()) this.positionSelection();
  }

  protected positionSelection(): void {
    const prose = this.prose;
    const selected = prose?.selection.point();
    if (!prose || !selected) {
      this.selection.set(null);
      return;
    }
    const area = (this.listening() ? this.scroller() : this.pane()).nativeElement.getBoundingClientRect();
    this.selection.set({
      ...selected,
      floor: area.top,
      // The words are out of sight: the bar waits for them to come back.
      away: selected.bottom < area.top || selected.top > area.bottom,
      comment: Boolean(prose.comments.selection()),
      listen: Boolean(prose.listening.sentences(prose.listening.selection()).length),
    });
  }

  private trackSpelling(): void {
    effect((onCleanup) => {
      this.proseRevision();
      const rules = this.mentions.rulesRevision();
      const work = this.openWork.work();
      // The practice guide reads its own spelling while it stands over the writing: one check at a time.
      if (this.practice.open() || !this.editorReady() || !this.prose || !work || !this.view() || this.reading()) return;
      onCleanup(this.spelling.refresh(this.prose, work.id, rules));
    });
  }

  private stop(): void {
    this.spelling.reset();
    this.listen.stop();
    this.bridge.editor = null;
    this.prose?.destroy();
    this.prose = null;
  }
}

function isListenShortcut(event: KeyboardEvent): boolean {
  return event.metaKey && event.altKey && !event.shiftKey && !event.ctrlKey && !event.repeat && !event.isComposing
    && (event.code === 'KeyL' || event.key.toLowerCase() === 'l');
}

/** Whether a key press is undo or redo outside any text field, and which. */
function sceneHistoryKey(event: KeyboardEvent): { redo: boolean } | null {
  const key = event.key.toLowerCase();
  const field = event.target instanceof Element && event.target.closest('[contenteditable="true"], input, textarea, ki-input, ki-textarea');
  if (!(event.metaKey || event.ctrlKey) || event.defaultPrevented || field) return null;
  return key === 'z' || key === 'y' ? { redo: key === 'y' || event.shiftKey } : null;
}
