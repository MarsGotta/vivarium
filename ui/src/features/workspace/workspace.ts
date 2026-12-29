import { ChangeDetectionStrategy, Component, DestroyRef, Injector, afterNextRender, computed, effect, inject, signal, untracked, viewChild, type WritableSignal } from '@angular/core';
import { KiIcon, KiIconButton, KiKbd } from '@kimen/angular';
import { es } from '../../copy/es';
import type { BranchView, MentionRow, PlaceKind, RevealTarget, ReviewStage } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { BranchDialogs } from '../../state/branch-dialogs';
import { AuthorPages } from '../../state/author-pages';
import { PracticeStore } from '../../state/practice.store';
import { RulesStore } from '../../state/rules.store';
import { VoiceStore } from '../../state/voice.store';
import { LayoutStore } from '../../state/layout.store';
import { SpaceStore } from '../../state/space.store';
import { EditorBridge } from '../../state/editor-bridge';
import { MetricsStore } from '../../state/metrics.store';
import { BookRequest } from '../../state/book.store';
import { NotebookStore } from '../../state/notebook.store';
import { ShellActions } from '../../state/shell-actions';
import { DraftStore } from '../../state/draft.store';
import { matchesShortcut } from '../../rules/dictation';
import { isTalkKey, isWindowKey } from '../../rules/focus';
import type { AuthorPage as ShownPage, CentreView, Place as ScreenPlace } from '../../rules/screen';
import { DocumentViewsStore, modeKey } from '../../state/document-views.store';
import { type Place, type ViewName, samePlace } from '../../rules/history';
import { ScreenHistory } from '../../state/screen-history';
import { DictationStore } from '../../state/dictation.store';
import { ChatList } from '../../state/chat-list';
import { ChatStore } from '../../state/chat.store';
import { ListenStore } from '../../state/listen.store';
import { type PlaceRequest, WorkStore } from '../../state/work.store';
import { MapPanel } from '../../state/map-panel';
import { SearchStore } from '../../state/search.store';
import { SearchStrip, SearchView } from '../search';
import { searchJourney } from './search-journey';
import { CommentsStore } from '../../state/comments.store';
import { ApprovalStore } from '../../state/approval.store';
import { ViewMemory } from '../../state/view-memory';
import { WorkViewsStore } from '../../state/work-views.store';
import { WorkspaceViews } from '../../state/workspace-views';
import { leaveField, questionOpen } from '../../shared/leave-field';
import { PLACE_OF_VIEW } from './navigator-places';
import { TreeSettings } from '../tree-settings';
import { TreeSettingsRequest } from '../../state/tree-settings.request';
import { PlaceWait } from './place-wait';
import { FocusAssistant } from '../chat';
import { WorkMap } from '../maps';
import { WorkCalendar } from '../calendar';
import { WorkTimeline } from '../timeline';
import { MetricsPane } from '../metrics';
import type { PartTarget } from '../../rules/metrics-board';
import { NotebookPane } from '../notebook';
import { RootDialogs, RootNameDialog, RootPane } from '../roots';
import { AuthorPage } from './author-page';
import { CloudFoot } from '../cloud';
import { CloudStore } from '../../state/cloud.store';
import { ColumnHandle } from './column-handle';
import { ColumnsRoom } from './columns-room';
import { RootsViews } from './roots-views';
import { CycleCloseScreen } from './cycle-close';
import { BranchDialog } from './branch-dialog';
import { ConflictDialog } from './conflict-dialog';
import { DraftDialog } from './draft-dialog';
import { DictationPill } from './dictation-pill';
import { EditorPane } from './editor-pane';
import { Navigator } from './navigator';
import { Panel } from './panel';
import { PublicationDialogs } from './publication-dialogs';
import { StatusBar } from './status-bar';
import { TitleBar } from './title-bar';
import { AddToRootHost } from '../add-to-root';
import { OutsideCard } from '../outside-files';
import { OutsideStore } from '../../state/outside.store';
import type { OutsideRow } from '../../rules/outside-files';
import { Toast } from './toast';
import { WholeChat } from './whole-chat';

/** The window width below which the panel folds by itself (PropModelo): the author may open it again over the text. */
const NARROW_WINDOW = '(max-width: 1199px)';

/** The workspace of an open work, as SinIA draws it: title bar, navigator, editor, panel and status bar. */
import { TemplatesStore } from '../../state/templates.store';
import { TemplateDialogs, TemplatesPage } from '../templates';

@Component({
  selector: 'vv-workspace',
  changeDetection: ChangeDetectionStrategy.OnPush,
  providers: [ListenStore, MetricsStore, DraftStore, ScreenHistory, WorkspaceViews, MapPanel, ViewMemory, SearchStore],
  imports: [SearchStrip, SearchView, AddToRootHost, WholeChat, FocusAssistant, PlaceWait, AuthorPage, BranchDialog, ColumnHandle, ColumnsRoom, KiIcon, KiIconButton, KiKbd, MetricsPane, Toast, TitleBar, Navigator, EditorPane, Panel, StatusBar, ConflictDialog, PublicationDialogs, NotebookPane, RootPane, RootNameDialog, RootDialogs, WorkMap, WorkTimeline, RootsViews, WorkCalendar, CycleCloseScreen, DraftDialog, DictationPill, OutsideCard, TemplateDialogs, TemplatesPage, CloudFoot, TreeSettings],
  templateUrl: './workspace.html',
  styleUrl: './workspace.css',
  host: { '(document:keydown)': 'keydown($event)' },
})
export class Workspace {
  protected readonly layout = inject(LayoutStore);
  /** The widths the author gave the side columns come back with the workspace. */
  private readonly layoutLoaded = this.layout.load();
  protected readonly metrics = inject(MetricsStore);
  private readonly history = inject(ScreenHistory);
  protected readonly canForward = this.history.canForward;
  protected readonly branchDialogs = inject(BranchDialogs);
  private readonly engine = inject(Engine);
  private readonly bridge = inject(EditorBridge);
  private readonly injector = inject(Injector);
  private readonly documentViews = inject(DocumentViewsStore);
  protected readonly focusCopy = es.focus;
  protected readonly focused = signal(false);
  private readonly assistant = viewChild(FocusAssistant);
  /** The card of the AI beside the text, or the way to connect one. */
  protected readonly assistantOpen = signal(false);
  /** She is typing in focus mode: its controls nearly go out, until the mouse moves. */
  protected readonly quiet = signal(false);

  private readonly closeRuns = new Map<string, Promise<ReviewStage>>();

  protected readonly runClose = async (workId: string, branchId: string, prepared: boolean): Promise<ReviewStage> => {
    const run = this.closeRuns.get(branchId);
    if (run) return run;
    if (prepared) return 'done';
    const started = this.engine.runCycleClose(workId, branchId).finally(() => this.closeRuns.delete(branchId));
    this.closeRuns.set(branchId, started);
    return started;
  };

  private readonly dictation = inject(DictationStore);
  protected readonly listen = inject(ListenStore);
  protected readonly store = inject(WorkStore);
  protected readonly outside = inject(OutsideStore);
  protected readonly drafts = inject(DraftStore);
  protected readonly chat = inject(ChatStore);
  private readonly views = inject(WorkspaceViews);
  protected readonly workViews = inject(WorkViewsStore);
  protected readonly seeCopy = es.navigator.see;
  protected readonly mapOpen = this.views.mapOpen;
  protected readonly mapScope = this.views.mapScope;
  protected readonly timelineOpen = this.views.timelineOpen;
  protected readonly calendarOpen = this.views.calendarOpen;
  private readonly searchOpen = this.views.searchOpen;
  protected readonly treeSettingsOpen = this.views.treeSettingsOpen;
  private readonly treeSettings = inject(TreeSettingsRequest);
  /** The card asked for the settings of the work that has just opened. */
  private readonly askedSettings = effect(() => {
    const asked = this.treeSettings.workId();
    if (!asked || this.store.work()?.id !== asked) return;
    untracked(() => {
      this.treeSettings.workId.set(null);
      void this.openView('tree-settings');
    });
  });
  protected readonly timelineScope = this.views.timelineScope;
  protected readonly canonOpen = this.views.canonOpen;
  protected readonly knowledgeOpen = this.views.knowledgeOpen;
  /** The chat at the whole window, which every place that shows the conversation knows of. */
  protected readonly chatOpen = this.chat.whole;
  private readonly chatClosed = inject(DestroyRef).onDestroy(() => this.chatOpen.set(false));
  private readonly chatList = inject(ChatList);
  /** Where she was when the chat took the window. */
  private under: { readonly view: Place | null; readonly key: string } | null = null;
  /** The panel the author opened on a place that starts without it goes away when the author goes somewhere else. */
  private readonly rootPanelReset = effect(() => {
    this.panelPlace();
    untracked(() => this.store.rootPanel.set(false));
  });
  /** The root card's «Abrir en el mapa» and the menus' «Ver en el mapa» open the map from wherever the author is. */
  private readonly mapRequested = effect(() => {
    if (this.store.mapRequest() && !untracked(this.mapOpen)) void this.toggleMap();
  });
  /** «Añadir material…»: the material comes to the centre with its box asked for. */
  private async addMaterial(): Promise<void> {
    if (!this.canonOpen()) await this.toggleCanon();
    this.workViews.adding.set(true);
  }

  /** «Citar en …»: back to the writing, and the quote goes where the caret was left. */
  private readonly quoting = effect(() => {
    const quote = this.store.quoteRequest();
    if (!quote) return;
    untracked(() => {
      this.store.quoteRequest.set(null);
      this.returnToEditor();
      setTimeout(() => this.bridge.editor?.insertQuote(quote.words, quote.source, quote.path));
    });
  });

  /** A root's «Canon» link, or any request for the lines a name speaks, opens the canon view. */
  private readonly canonRequested = effect(() => {
    if (this.store.canonRequest() !== null && !untracked(this.canonOpen)) void this.toggleCanon();
  });
  /** An old note about who knows what is read in Quién sabe qué, wherever she asked for it from. */
  private readonly knowledgeRequested = effect(() => {
    if (this.store.knowledgeRequest() !== null && !untracked(this.knowledgeOpen)) void this.toggleKnowledge();
  });
  /** A place or a root the Settings window asked for opens here, in its work. */
  private readonly requestedOpen = effect(() => {
    const request = this.store.openRequest();
    if (!request || !this.store.work()) return;
    untracked(() => {
      this.store.openRequest.set(null);
      if ('passage' in request && request.byItself && (this.covered() !== null || this.cycleClose())) return;
      // The place asked for is where the author goes next: the cycle close standing over the work gives way, as «Atrás» does.
      this.cycleClose.set(null);
      void this.openAsked(request);
    });
  });
  private templatesKey(): string | null {
    const shown = this.store.roots.templates();
    return shown ? `templates:${shown.editing ?? ''}` : null;
  }
  private readonly templates = inject(TemplatesStore);
  /** Whatever opens a branch, a root or the notebook in the centre takes the place of a view that stood there. */
  private readonly placeKey = computed(() => [this.store.current()?.id, this.store.roots.view()?.summary.id, this.store.roots.notebookOpen(), this.store.roots.draft() !== null, this.templatesKey()].join('|'));
  private readonly placeOpened = effect(() => {
    const key = this.placeKey();
    untracked(() => {
      // A change she accepts in the chat may open the part it is for, and goes back to the one she had.
      if (this.chatOpen() && (this.chat.busy() || key === this.under?.key)) return;
      this.closeAuthorPages();
      // The close of the cycle of the very part that opened stays: opening the part is how it was reached.
      // A change of levels leaves no text open: «Ajustes del árbol», where it was asked for, stays.
      const kept = this.treeSettingsOpen() && !this.store.current();
      if (this.viewOpen() && !this.closingCurrent() && !kept) this.closeViews();
    });
  });
  protected readonly title = computed(() => (this.authorPage() ? this.space() : this.store.work()?.title ?? ''));
  /** Whether the work's kit tells the story's own time: a work that does not has no timeline to open. */
  protected readonly storyTime = computed(() => this.store.work()?.storyTime ?? true);
  private readonly spaces = inject(SpaceStore);
  /** The space's name: the space keeps none of its own (vivarium.yml is empty), so it is the name of its folder. */
  protected readonly space = computed(() => {
    const status = this.spaces.status();
    return status?.kind === 'space' ? status.folder : '';
  });
  private readonly shell = inject(ShellActions);
  private readonly book = inject(BookRequest);
  /** What the buttons of the title bar do, and the macOS menu with them: both run the same handler. */
  private readonly actions = (() => {
    const when = (): boolean => !this.cycleClose() && !this.publication();
    const owned = [
      // The place of «Marcar como publicada» is «Aprobar»'s in a work that comes out together.
      this.shell.register('publish', () => void this.publishOrApprove(), () => when() && this.canPublishOrApprove()),
      this.shell.register('outputs', () => this.openOutputs(), () => when() && this.store.current()?.publishable === true),
      this.shell.register('close', () => void this.openCycleClose(), () => when() && this.closeTarget() !== null),
      this.shell.register('focus', () => this.enterFocus(), () => when() && !this.focused() && this.store.current() !== null && !this.store.roots.active() && !this.viewOpen()),
      this.shell.register('addMaterial', () => void this.addMaterial(), () => when() && this.store.work() !== null),
      this.shell.register('treeSettings', () => void this.openView('tree-settings'), () => when() && this.store.work() !== null),
      this.shell.register('publishWork', () => this.book.workId.set(this.store.work()?.id ?? null), () => when() && this.store.work() !== null),
      this.shell.register('map', () => void this.toggleMap(), () => !this.publication()),
      this.shell.register('chat', () => this.toggleChat(), () => !this.publication() && this.store.work() !== null),
      this.shell.register('metrics', () => this.toggleMetrics(), () => !this.publication()),
      this.shell.register('reveal', () => void this.revealBranch(), () => when() && this.store.current() !== null && !this.store.roots.active()),
      this.shell.register('navigator', () => this.toggleLateral(), () => !this.focused()),
      this.shell.register('panel', () => this.togglePanel(), () => !this.focused()),
      this.shell.register('search', () => this.openSearch(), () => !this.publication() && this.store.work() !== null),
    ];
    inject(DestroyRef).onDestroy(() => owned.forEach((release) => release()));
  })();
  /** The way to the place the author is in, as the title bar draws it after the work: the section, then the element. */
  protected readonly trail = computed<readonly string[]>(() => {
    if (this.authorPage()) return this.authorTrail();
    const closing = this.cycleClose()?.branch;
    if (closing) return [es.cycleClose.crumb, [closing.trail.at(-2), closing.label].filter(Boolean).join(es.titleBar.crumbSeparator)];
    const view = this.openViewName();
    return view ? this.viewTrail(view) : this.writingTrail();
  });
  /**
   * The map, the metrics and the views of the Árbol stand by their own name (PropBarra). A chapter one is narrowed to follows
   * its name, and the material adds what is open in it.
   */
  private viewTrail(view: ViewName): readonly string[] {
    const place = this.store.canonPlace();
    switch (view) {
      case 'map':
        return [this.scoped(es.maps.title, this.mapScope())];
      case 'timeline':
        return [this.scoped(es.timeline.title, this.timelineScope())];
      case 'canon':
        return [this.workViews.materialName(), ...(place ? [place] : [])];
      case 'knowledge':
        return [es.whoKnows.crumb];
      case 'calendar':
        return [es.calendar.title];
      case 'chat':
        return [es.chat.label];
      case 'search':
        return [es.search.name];
      case 'tree-settings':
        return [es.treeSettings.title];
      default:
        return [es.metrics.title];
    }
  }

  protected readonly navigatorShown = this.store.navigatorShown;
  protected readonly panelShown = this.store.panelShown;
  /** The lateral gives its place to the list of conversations while the chat takes the window: the bar's toggle is for what is there. */
  protected readonly navigatorHidden = computed(() => this.focused() || this.chatOpen() || !this.navigatorShown());
  protected readonly lateralShown = computed(() => (this.chatOpen() ? this.chatList.shown() : this.navigatorShown()));

  protected toggleLateral(): void {
    if (this.chatOpen()) this.chatList.toggle();
    else this.navigatorShown.set(!this.navigatorShown());
  }

  /** Whether the panel was folded by the window being narrow, not by the author: it comes back when the window grows. */
  private foldedByWidth = false;
  /** The panel folds by itself only below 1200 points, and comes back above them if the author did not fold it. */
  private readonly narrowWindow = (() => {
    const query = window.matchMedia(NARROW_WINDOW);
    const apply = (narrow: boolean): void => {
      if (narrow && this.panelShown()) {
        this.foldedByWidth = true;
        this.panelShown.set(false);
      } else if (!narrow && this.foldedByWidth) {
        this.foldedByWidth = false;
        this.panelShown.set(true);
      }
    };
    const listener = (event: MediaQueryListEvent): void => apply(event.matches);
    apply(query.matches);
    query.addEventListener('change', listener);
    inject(DestroyRef).onDestroy(() => query.removeEventListener('change', listener));
  })();

  /** A document of the work is open in the editor (Semilla, Tono, Escaleta, Dónde estamos): the panel opens folded then, as PropDocumento draws it. */
  private readonly documentOpen = computed(() => {
    const id = this.store.current()?.id;
    return id !== undefined && !this.store.roots.active() && (this.store.work()?.documents ?? []).some((document) => document.id === id);
  });
  private foldedByDocument = false;
  private readonly documentFold = effect(() => {
    const document = this.documentOpen();
    untracked(() => {
      if (document && this.panelShown()) {
        this.foldedByDocument = true;
        this.panelShown.set(false);
      } else if (!document && this.foldedByDocument) {
        this.foldedByDocument = false;
        this.panelShown.set(true);
      }
    });
  });

  protected readonly cycleClose = signal<{ workId: string; branch: BranchView; justPublished: boolean } | null>(null);
  protected readonly publication = signal<{ workId: string; branch: BranchView; outputsOnly: boolean } | null>(null);
  /** Whether the close that is open has its proposals prepared, which the status bar says. */
  protected readonly closeReady = signal(false);
  /** The window is covered by a question: the publish dialog or the outputs. */
  protected readonly covered = computed(() => (this.publication() ? '' : null));
  private readonly voice = inject(VoiceStore);
  private readonly practice = inject(PracticeStore);
  private readonly rules = inject(RulesStore);
  private readonly pages = inject(AuthorPages);
  private readonly cloud = inject(CloudStore);
  /** One of the author's own pages (voice, practice guide, preferences) stands in the centre: the lateral and the bar stay. */
  protected readonly authorPage = computed(() => this.voice.open() || this.practice.open() || this.rules.open() || this.cloud.open());
  /** Preferencias and Topes belong to Tu voz, and the bar says so. */
  private authorTrail(): readonly string[] {
    return this.rules.open() && !this.practice.open() ? [es.voice.title, this.authorPageName()] : [this.authorPageName()];
  }

  /** The name of that page, for the bar. */
  private readonly authorPageName = computed(() => {
    if (this.cloud.open()) return es.cloud.title;
    if (this.practice.open()) return this.practice.document() === 'practiceLog' ? es.practice.log : es.practice.guide;
    if (this.rules.open()) return this.rules.page() === 'caps' ? es.caps.title : es.preferences.title;
    return es.voice.title;
  });
  /** A view of the work (the map, the metrics, the timeline…) or the close of a cycle stands in the centre. */
  private readonly workView = computed(() => this.openViewName() !== null || this.cycleClose() !== null);
  /** Something stands in the centre in place of the writing: a view of the work, its close or a page of the author's. */
  protected readonly viewOpen = computed(() => this.authorPage() || this.workView());
  /** Whether the close in the centre is of the part that is open: the lateral keeps the part marked then (Cierre). */
  private closingCurrent(): boolean {
    const closing = this.cycleClose()?.branch.id;
    return closing !== undefined && closing === this.store.current()?.id && !this.store.roots.active();
  }
  /** The lateral marks the place in the centre only: a view or a page over it takes the mark away from it. */
  private readonly centreTaken = effect(() => {
    const taken = this.viewOpen() && !this.closingCurrent();
    untracked(() => this.views.centreTaken.set(taken));
  });
  /** A view of the lateral opened over the author's page: the page gives way, as a view gives way to another. */
  private readonly viewOverPage = effect(() => {
    if (this.workView()) untracked(() => this.closeAuthorPages());
  });
  /** One of the author's pages opened over a view: the view gives way, so the two never share the centre. */
  private readonly pageOverView = effect(() => {
    if (!this.authorPage()) return;
    untracked(() => {
      if (this.workView()) this.closeViews();
    });
  });
  /** The author's pages give way; the guide saves what was typed first, and stays with its notice when it cannot. */
  private closeAuthorPages(): void {
    if (this.authorPage()) void this.pages.closeAll();
  }
  private readonly openViewName = computed<ViewName | null>(() => {
    const flags: readonly [boolean, ViewName][] = [
      [this.mapOpen(), 'map'], [this.timelineOpen(), 'timeline'], [this.canonOpen(), 'canon'], [this.knowledgeOpen(), 'knowledge'], [this.calendarOpen(), 'calendar'], [this.chatOpen(), 'chat'], [this.searchOpen(), 'search'], [this.treeSettingsOpen(), 'tree-settings'],
    ];
    const metrics = this.metrics.view();
    return flags.find(([open]) => open)?.[1] ?? (metrics ? (metrics === 'craft' ? 'metrics-craft' : 'metrics-roots') : null);
  });
  /** Where the author is now, as «Atrás» remembers it: a view, the notebook, a root or the branch in the editor. */
  private readonly place = computed<Place | null>(() => {
    const view = this.openViewName();
    if (view) return { kind: 'view', view };
    if (this.store.roots.notebookOpen()) return { kind: 'notebook', section: this.store.roots.notebookSection() };
    const templates = this.store.roots.templates();
    if (templates) return { kind: 'templates', id: templates.editing };
    const root = this.store.roots.view()?.summary.id;
    if (root) return { kind: 'root', id: root };
    const branch = this.store.current()?.id;
    return branch ? { kind: 'branch', id: branch } : null;
  });
  private last: Place | null = null;
  /** While «Atrás» moves the author, the places it passes through are not new ones to remember. */
  private walking = 0;
  private moving = false;
  private readonly recorder = effect(() => {
    const now = this.place();
    untracked(() => {
      if (this.walking === 0 && this.last && now && !samePlace(this.last, now)) {
        this.history.note(this.last);
        this.history.clearAhead();
      }
      if (now) this.last = now;
    });
  });
  protected readonly search = searchJourney({
    place: this.place,
    focused: computed(() => this.focused()),
    openPage: () => this.toggleView('search', this.searchOpen),
    openRoot: (id) => this.openViewRoot(id),
    openChat: async () => {
      if (!this.chatOpen()) await this.openChat();
    },
    openKnowledge: async () => {
      if (!this.knowledgeOpen()) await this.toggleKnowledge();
    },
    openMaterial: async (document, line) => {
      if (!this.canonOpen()) await this.toggleCanon();
      this.store.canonRequest.set({ document, line });
    },
    closeViews: () => this.closeViewsForPlace(),
    focus: (on) => this.setFocus(on),
    passing: (move) => this.passing(move),
  });
  protected readonly calendarWork = computed(() => (this.calendarOpen() ? this.store.work()?.id ?? null : null));

  private writingTrail(): readonly string[] {
    // The notebook is a place of its own: the trail must not keep the branch the author came from.
    const roots = this.store.roots;
    if (roots.notebookOpen()) return [es.notebook.name, ...this.notebookSectionTrail()];
    if (roots.templates()) return [es.roots.tab, es.templates.title, ...(this.templates.edited() ? [this.templates.edited()?.title ?? ''] : [])];
    return roots.view() || roots.draft() ? this.rootTrail() : this.branchTrail();
  }

  /** The name of the section the Cuaderno is open at, when it is open at one. */
  private notebookSectionTrail(): readonly string[] {
    const kind = this.store.roots.notebookSection();
    const known = es.notebook.sections as Record<string, { name: string } | undefined>;
    return kind ? [known[kind]?.name ?? kind] : [];
  }

  /** Raíces, the type, then the root: the way to the root card that is open. */
  private rootTrail(): readonly string[] {
    const roots = this.store.roots;
    const view = roots.view();
    return [es.roots.tab, roots.type()?.plural ?? view?.summary.typeId ?? '', view?.summary.name ?? es.roots.menu].filter(Boolean);
  }

  /** The way to the open branch; a page of the Árbol belongs to the whole work, so its name follows it at once. */
  private branchTrail(): readonly string[] {
    return (this.store.current()?.trail ?? []).filter((level): level is string => Boolean(level));
  }

  private scoped(view: string, scope: string): string {
    return scope ? `${view}${es.titleBar.crumbSeparator}${scope}` : view;
  }

  /** «Mostrar en el Finder» of the macOS menu: the file of the branch that is open, which the engine resolves. */
  private async revealBranch(): Promise<void> {
    const workId = this.store.work()?.id;
    const branchId = this.store.current()?.id;
    if (workId && branchId) await this.engine.revealInFinder({ kind: 'branch', workId, branchId }).catch(() => undefined);
  }

  protected enterFocus(): void {
    if (this.store.resume()) this.store.follow();
    this.listen.stop();
    this.setFocus(true);
  }

  protected leaveFocus(): void {
    if (this.focused() && !this.store.conflict()) this.setFocus(false);
  }

  /** «Abrir en el panel, fuera del modo foco»: the same conversation, where the panel shows it. */
  protected openInPanel(): void {
    this.setFocus(false);
    this.chat.compose();
  }

  /** Focus is for the writing: when the centre leaves the editor for a view, a page, a root or the Cuaderno, it ends. */
  private readonly focusFollowsEditor = effect(() => {
    const away = this.viewOpen() || this.store.roots.active() || this.store.current() === null;
    if (away && this.focused()) untracked(() => this.endFocus());
  });
  /** Leaving the work in focus mode gives the window its buttons back. */
  private readonly focusChromeReset = inject(DestroyRef).onDestroy(() => {
    if (this.focused()) void this.engine.setFocusChrome(false).catch(() => undefined);
  });

  private endFocus(): void {
    this.focused.set(false);
    void this.engine.setFocusChrome(false).catch(() => undefined);
  }

  private setFocus(focused: boolean): void {
    this.focused.set(focused);
    this.assistantOpen.set(false);
    this.quiet.set(false);
    this.bridge.editor?.focusCaret();
    void this.engine.setFocusChrome(focused).catch(() => undefined);
  }

  /** Option-Space starts and stops the dictation from any field. Nothing else is typed by it. */
  protected dictationShortcut(event: KeyboardEvent): void {
    if (event.isComposing || !matchesShortcut(event, this.dictation.settings().shortcut)) return;
    event.preventDefault();
    if (!event.repeat) this.dictation.toggle();
  }

  /** ⌘[ goes back and ⌘] forward, as the buttons do; the dictation shortcut is read as before. */
  protected keydown(event: KeyboardEvent): void {
    if (isStepKey(event)) {
      event.preventDefault();
      if (!event.repeat) void (event.key === '[' ? this.goBack() : this.goForward());
      return;
    }
    if (this.placeShortcut(event)) return;
    if (this.focused() && isTalkKey(event)) this.talk(event);
    else this.dictationShortcut(event);
  }

  /** ⇧⌘F opens the search and ⇧⌘J the chat at the whole window, from anywhere. */
  private placeShortcut(event: KeyboardEvent): boolean {
    const run = isSearchKey(event) && this.shell.can('search') ? () => this.openSearch() : isWindowKey(event) && this.shell.can('chat') ? () => this.toggleChat() : null;
    if (!run) return false;
    event.preventDefault();
    if (!event.repeat) run();
    return true;
  }

  /** «Buscar en toda la obra», from wherever she is; on the page already, the words are selected to write over them (E85). */
  protected openSearch(): void {
    if (!questionOpen()) void this.search.open();
  }

  private async passing(move: () => Promise<void>): Promise<void> {
    this.walking += 1;
    try {
      await move();
    } finally {
      this.arrive();
    }
  }

  private talk(event: KeyboardEvent): void {
    event.preventDefault();
    if (!event.repeat) this.assistant()?.toggle();
  }

  /** «Atrás»: the screen the author was on before this one; with none to go back to, one level up the trail. */
  protected async goBack(): Promise<void> {
    if (this.moving || this.publication() || questionOpen()) return;
    leaveField();
    if (this.authorPage()) {
      this.closeAuthorPages();
      return;
    }
    if (this.cycleClose()) {
      this.cycleClose.set(null);
      return;
    }
    this.moving = true;
    this.walking += 1;
    try {
      if (await this.restoreBack()) return;
      if (this.place()?.kind === 'branch' || this.place() === null) void this.close();
      else this.returnToEditor();
    } finally {
      this.moving = false;
      this.arrive();
    }
  }

  /** «Adelante»: the screen «Atrás» came from, when there is one. */
  protected async goForward(): Promise<void> {
    if (this.moving || this.publication() || this.cycleClose() || questionOpen()) return;
    leaveField();
    this.moving = true;
    this.walking += 1;
    try {
      let target = this.history.takeAhead(this.place());
      while (target && !await this.tryRestore(target)) target = this.history.takeAhead(this.place());
    } finally {
      this.moving = false;
      this.arrive();
    }
  }

  /** The walk ends once the screen it led to is drawn: what the author opens from then on is somewhere new. */
  private arrive(): void {
    afterNextRender(() => {
      this.walking -= 1;
      this.last = untracked(this.place) ?? this.last;
    }, { injector: this.injector });
  }

  /** Goes back to the newest remembered place that is still there; false when none is left. */
  private async restoreBack(): Promise<boolean> {
    let target = this.history.take(this.place());
    while (target && !await this.tryRestore(target)) target = this.history.take(this.place());
    return target !== null;
  }

  /** Goes to a remembered place; false when it is gone (a part deleted or archived since), so the next one is tried. */
  private async tryRestore(target: Place): Promise<boolean> {
    try {
      await this.restore(target);
      return true;
    } catch {
      return false;
    }
  }

  private async restore(target: Place): Promise<void> {
    if (target.kind === 'view') {
      // Going back to a view finds it with what was chosen in it; opening it anew does not.
      const kept = this.viewMemory.recall(target.view);
      await this.showView(target.view);
      this.viewMemory.keep(target.view, kept);
      return;
    }
    this.closeViews();
    if (target.kind === 'branch') await this.store.openBranch(target.id);
    else if (target.kind === 'root') await this.store.openMentionRoot(target.id);
    else if (target.kind === 'templates') await this.templates.open(target.id);
    else await this.store.openNotebook(null, target.section);
    this.search.returned(target);
  }

  private async showView(view: ViewName): Promise<void> {
    if (view === 'map') await this.toggleMap();
    else if (view === 'timeline') await this.toggleTimeline();
    else if (view === 'canon') await this.toggleCanon();
    else if (view === 'knowledge') await this.toggleKnowledge();
    else if (view === 'calendar') await this.toggleCalendar();
    else if (view === 'chat') await this.openChat();
    else if (view === 'search') await this.toggleView('search', this.searchOpen);
    else if (view === 'tree-settings') await this.toggleView('tree-settings', this.treeSettingsOpen);
    else {
      this.toggleMetrics();
      this.metrics.view.set(view === 'metrics-craft' ? 'craft' : 'roots');
    }
  }

  private closeViews(): void {
    this.cycleClose.set(null);
    this.mapOpen.set(false);
    this.timelineOpen.set(false);
    this.canonOpen.set(false);
    this.knowledgeOpen.set(false);
    this.calendarOpen.set(false);
    this.chatOpen.set(false);
    this.searchOpen.set(false);
    this.treeSettingsOpen.set(false);
    this.metrics.view.set(null);
  }

  /** Back to the library: no page of the author is left over it. */
  protected async close(): Promise<void> {
    if (!await this.pages.closeAll()) return;
    await this.store.closeWork();
  }

  /** The cycle actions work on the open branch: a root, the map or the metrics give way to the editor first. */
  protected returnToEditor(): void {
    this.closeAuthorPages();
    this.closeViews();
    const current = this.store.current();
    const roots = this.store.roots;
    if (roots.active() && current) void this.store.openBranch(current.id);
    else if (!current && this.store.resume()) this.store.follow();
    // A work with no part open yet: the root or the Cuaderno closes, once what was typed in it is saved.
    else if (!current && (roots.view() !== null || roots.notebookOpen() || roots.templates() !== null) && roots.draft() === null) void this.store.enterRoots(async () => roots.leave());
  }

  /**
   * The places that open with the panel folded, as their boards draw them (PropPersonaje, PropCuaderno, PropCronologia,
   * PropCanon, the author's pages): every view but the map, a root's card and the Cuaderno. The panel shows there only once
   * the author opens it, with its toggle or by asking the AI about a root. The writing and the map keep it as the author left it.
   */
  private readonly panelFolds = computed(() => (this.viewOpen() ? !this.mapOpen() : this.store.roots.active()));
  /** Where the author is, for the panel opened on a place that starts without it. */
  private readonly panelPlace = computed(() => `${this.openViewName() ?? ''}|${this.authorPage()}|${this.placeKey()}`);
  protected readonly panelAllowed = computed(() => !this.panelFolds() || this.store.rootPanel());
  /** Whether the panel is on screen: its toggle in the bar shows pressed only then. */
  protected readonly panelOpen = computed(() => this.panelAllowed() && !this.focused() && this.listen.session() === null && (this.panelFolds() ? this.store.rootPanel() : this.panelShown()));

  private readonly viewMemory = inject(ViewMemory);
  private readonly panelComments = inject(CommentsStore);
  protected readonly approval = inject(ApprovalStore);
  private readonly mapPanel = inject(MapPanel);
  /** What the author chooses on the map shows in the panel, which opens for it when it was folded. */
  private readonly mapPanelOpens = effect(() => {
    const asked = this.mapPanel.asked();
    if (asked) untracked(() => this.panelShown.set(true));
  });
  private readonly mapPanelShown = effect(() => this.mapPanel.shown.set(this.panelOpen()));

  /** The panel's toggle: on a place that starts without the panel it opens it there only; elsewhere it is the author's choice. */
  protected togglePanel(): void {
    if (this.chatOpen()) return void this.leaveChat();
    if (this.panelFolds()) this.store.rootPanel.set(!this.panelOpen());
    else this.panelShown.set(!this.panelShown());
  }

  /** Whether the bar's «⋯» is the place's own: what is open is not a part of the tree, whose «⋯» holds the cycle's actions. */
  protected readonly placeMore = computed(() => this.viewOpen() || this.store.roots.active() || this.store.current()?.publishable !== true);

  /** «Mostrar en el Finder» of the bar's «⋯»: the file of what is open, or the folder of the work (or of the space, for the author's pages). */
  protected revealPlace(): void {
    const workId = this.store.work()?.id;
    if (!workId) return;
    void this.engine.revealInFinder(this.revealTarget(workId)).catch(() => undefined);
  }

  private ofWholeWork(): boolean {
    return this.store.roots.notebookOpen() || this.store.roots.templates() !== null;
  }

  private revealTarget(workId: string): RevealTarget {
    if (this.authorPage()) return { kind: 'space' };
    if ((this.viewOpen() && !this.cycleClose()) || this.ofWholeWork()) return { kind: 'work', workId };
    const root = this.store.roots.view()?.summary.id;
    if (root && this.store.roots.active()) return { kind: 'root', workId, rootId: root };
    const branchId = this.store.current()?.id;
    return branchId ? { kind: 'branch', workId, branchId } : { kind: 'work', workId };
  }

  /** Whether a root's page is open, which gives the bar its own two actions. */
  protected readonly rootOpen = computed(() => this.store.roots.view() !== null && !this.store.roots.draft() && !this.viewOpen());

  /** Whether a page of one section of the Cuaderno is open, which gives the bar its «Nueva entrada». */
  // Decisiones writes a new one at its top and Revisiones notes them by itself: only a kit's own sections have «Nueva entrada» in the bar.
  protected readonly notebookPage = computed(() => this.store.roots.notebookOpen() && !['decision', 'revision', 'note', null].includes(this.store.roots.notebookSection()) && !this.viewOpen());
  private readonly notebook = inject(NotebookStore);

  protected newNotebookEntry(): void {
    this.notebook.startEntry(this.store.roots.notebookSection());
  }

  /** «Mapa» and «Métricas» of the bar: each opens over the place, the map around the root that is open, and goes back when it is pressed again. */
  protected barView(view: 'map' | 'metrics'): void {
    if (view === 'metrics') {
      this.toggleMetrics();
      return;
    }
    const root = this.rootOpen() ? this.store.roots.view()?.summary.id : undefined;
    if (root) this.store.showOnMap(root);
    else void this.toggleMap();
  }

  /** Whether the bar offers how a document is seen: a page of the Árbol in the editor, or the practice guide. */
  protected readonly documentShown = computed(() => {
    if (this.practice.open()) return true;
    return this.documentOpen() && !this.viewOpen() && this.store.reading() === null && this.listen.session() === null;
  });

  /** «Preguntar a la IA» of the bar: the chat opens with the open root or document named in it. Nothing is sent. */
  protected askAboutPlace(): void {
    const roots = this.store.roots;
    const name = this.practice.open() ? this.authorPageName() : (roots.active() ? roots.view()?.summary.name : this.store.current()?.label);
    if (!name) return;
    this.chat.askAboutRoot(name);
    if (!this.panelFolds()) this.panelShown.set(true);
  }

  /** «Verla», on the notice of the view that appeared. */
  protected seeView(): void {
    const notice = this.workViews.notice();
    if (!notice) return;
    this.workViews.dismiss();
    void this.openView(PLACE_OF_VIEW[notice.view]);
  }

  /** The lateral's entries for the views: each opens its view in the centre, or stays on it when it is open already. */
  protected async openView(view: ViewName): Promise<void> {
    if (this.openViewName() === view) return;
    await this.showView(view);
  }

  /** What the lateral opened in the centre stands in place of any view that was there. */
  protected closeViewsForPlace(): void {
    this.closeAuthorPages();
    this.closeViews();
  }

  /** Opens a view over the place, with what was typed saved first; the one that is open closes, back to the place. */
  private async toggleView(name: ViewName, view: WritableSignal<boolean>, scope?: WritableSignal<string>): Promise<void> {
    if (view()) {
      view.set(false);
      return;
    }
    if (!await this.store.flushPending()) return;
    this.listen.stop();
    this.closeViews();
    scope?.set('');
    this.viewMemory.forget(name);
    view.set(true);
  }

  /** «Ampliar el chat a toda la ventana» of the panel, and ⇧⌘J from anywhere; pressed again, the conversation goes back to the panel. */
  protected toggleChat(): void {
    if (questionOpen()) return;
    void (this.chatOpen() ? this.leaveChat() : this.openChat());
  }

  private async openChat(): Promise<void> {
    const [place, key] = [this.place(), this.placeKey()];
    await this.toggleView('chat', this.chatOpen);
    if (!this.chatOpen()) return;
    this.under = { view: place?.kind === 'view' ? place : null, key };
    this.chat.memoryOpen.set(false);
    this.panelComments.tab.set('chat');
  }

  /** Back to the place she was in, with the conversation in the panel beside it; with none, to Dónde estamos. */
  protected async leaveChat(): Promise<void> {
    const view = this.under?.view;
    this.chatOpen.set(false);
    if (view) await this.tryRestore(view);
    else if (this.place() === null) await this.openWhereWeAre();
    afterNextRender(() => {
      this.keepPanel();
      this.chat.resumed.update((times) => times + 1);
    }, { injector: this.injector });
  }

  private async openWhereWeAre(): Promise<void> {
    const page = this.store.work()?.documents.find((document) => document.kind === 'whereWeAre');
    if (page) await this.store.openBranch(page.id);
  }

  protected toggleMap(): Promise<void> {
    return this.toggleView('map', this.mapOpen, this.mapScope);
  }

  protected toggleTimeline(): Promise<void> {
    return this.toggleView('timeline', this.timelineOpen, this.timelineScope);
  }

  /** A part chosen on the timeline opens in the editor. */
  protected async openTimelinePart(id: string): Promise<void> {
    await this.store.openBranch(id);
    if (this.store.current()?.id === id) this.timelineOpen.set(false);
  }

  protected async openTimelineMention(row: MentionRow): Promise<void> {
    await this.store.openMentionBranch(row);
    if (this.store.current()?.id === row.branchId) this.closeViewsForPlace();
  }

  /** A text that a view names: the views close over it, so that it is what she sees. */
  protected async openViewPart(id: string): Promise<void> {
    await this.store.openBranch(id);
    if (this.store.current()?.id === id) this.closeViewsForPlace();
  }

  protected toggleCanon(): Promise<void> {
    return this.toggleView('canon', this.canonOpen);
  }

  protected toggleKnowledge(): Promise<void> {
    return this.toggleView('knowledge', this.knowledgeOpen);
  }

  protected toggleCalendar(): Promise<void> {
    return this.toggleView('calendar', this.calendarOpen);
  }

  /** A part chosen on the calendar opens in the editor. */
  protected async openCalendarPart(id: string): Promise<void> {
    await this.store.openBranch(id);
    if (this.store.current()?.id === id) this.calendarOpen.set(false);
  }

  /** «Ver qué cambió»: the part, with what changed since it was approved, or its versions at its side. */
  protected async openCalendarChanges(id: string): Promise<void> {
    await this.openCalendarPart(id);
    if (this.store.current()?.id !== id) return;
    if (this.store.current()?.reopened) await this.approval.showChanges();
    else this.panelComments.tab.set('versiones');
  }

  /** «Dar por aprobada» a part another model reads first: she is taken to it, where its card says how that goes. */
  protected async approveFromCalendar(id: string): Promise<void> {
    await this.openCalendarPart(id);
    if (this.store.current()?.id === id && !this.approval.busy()) await this.approval.approve();
  }

  private canPublishOrApprove(): boolean {
    const part = this.store.current();
    if (part?.publishable !== true) return false;
    return this.store.work()?.installments === true ? part.status !== 'published' : part.status === 'draft';
  }

  /** What the menu's item does: the publish dialog, or approving the text and then its cycle close, as the title bar's button. */
  private async publishOrApprove(): Promise<void> {
    if (this.store.work()?.installments === true) return this.openPublish();
    const id = this.store.current()?.id;
    await this.approval.approve();
    const now = this.store.current();
    if (now?.id === id && now?.status === 'approved') await this.openCycleClose();
  }

  /** The metrics count what is typed and not saved yet, so they open without waiting for a save. */
  protected toggleMetrics(): void {
    if (this.metrics.view() !== null) {
      this.metrics.view.set(null);
      return;
    }
    this.listen.stop();
    this.closeViews();
    this.viewMemory.forget('metrics-roots');
    this.viewMemory.forget('metrics-craft');
    this.metrics.view.set('roots');
  }

  /** A part, or a paragraph of it, chosen on Métricas opens in the editor. */
  protected async openMetricsPart(target: PartTarget): Promise<void> {
    if (target.block === null) await this.store.openBranch(target.id);
    else await this.store.openBranchAt(target.id, target.block, target.sentence);
    if (this.store.current()?.id === target.id) this.metrics.view.set(null);
  }

  /** «Ver en la Escaleta». */
  protected async openOutlineDocument(): Promise<void> {
    const outline = this.store.work()?.documents.find((document) => document.kind === 'outline');
    if (outline) await this.openPlace({ kind: 'branch', id: outline.id });
  }

  /** A part, a document or a note of the notebook that the Settings window asked for opens over any view. */
  protected async openPlace(place: { kind: PlaceKind; id: string }): Promise<void> {
    if (place.kind === 'root') return this.openViewRoot(place.id);
    if (place.kind === 'entry') {
      if (await this.store.readInKnowledge(place.id)) return this.closeAuthorPages();
      await this.store.openNotebook(place.id);
    } else await this.store.openBranch(place.id);
    this.closeViewsForPlace();
  }

  private async openAsked(request: PlaceRequest): Promise<void> {
    if ('rootId' in request) return this.openViewRoot(request.rootId);
    if ('place' in request) return this.openPlace(request.place);
    if ('passage' in request) return this.openPassage(request);
    if ('form' in request) {
      await request.form();
      return this.closeViewsForPlace();
    }
    await this.openPlace({ kind: 'branch', id: request.close });
    await this.openCycleClose();
  }

  /**
   * A place the team's answer points at. The chat she came from stays beside it, where the place would fold the panel.
   * Without her click, nothing moves while a cycle's close or a publication stands over the work.
   */
  private async openPassage({ passage, byItself, missed }: Extract<PlaceRequest, { passage: unknown }>): Promise<void> {
    const beside = this.panelOpen() || this.chatOpen();
    if (passage.kind === 'root') await this.openViewRoot(passage.id);
    else {
      const work = this.store.work();
      if (work && passage.kind === 'document' && passage.quote !== null) this.documentViews.choose(modeKey(work.id, passage.id), 'text');
      await this.store.openBranchAtQuote(passage.id, passage.quote, byItself, missed);
      if (this.store.current()?.id === passage.id) this.closeViewsForPlace();
    }
    if (beside) afterNextRender(() => this.keepPanel(), { injector: this.injector });
  }

  private keepPanel(): void {
    this.store.rootPanel.set(true);
    this.panelShown.set(true);
  }

  /** Where she is, for what she writes to the team. */
  private currentPlace(): ScreenPlace {
    const roots = this.store.roots;
    const current = this.store.current()?.id ?? null;
    return {
      page: this.authorPageShown(),
      view: this.viewUnderChat(),
      notebook: roots.notebookOpen(),
      root: roots.view()?.summary.id ?? null,
      newRoot: roots.draft() !== null || roots.templates() !== null,
      branch: current,
      document: this.store.work()?.documents.find((document) => document.id === current)?.kind ?? null,
    };
  }

  /** The chat is where she talks, not what she talks about: with it at the whole window, she is where she was. */
  private viewUnderChat(): CentreView | null {
    const view = this.openViewName();
    const under = this.under?.view;
    const shown = view !== 'chat' ? view : under?.kind === 'view' ? under.view : null;
    return shown === 'chat' || shown === 'search' || shown === 'tree-settings' ? null : shown;
  }

  private authorPageShown(): ShownPage | null {
    if (this.cloud.open()) return 'cloud';
    if (this.practice.open()) return 'practice';
    if (this.rules.open()) return this.rules.page() === 'caps' ? 'caps' : 'preferences';
    return this.voice.open() ? 'voice' : null;
  }

  /** The chat asks the workspace where she is when she sends. */
  private readonly screenShared = (() => {
    const place = (): ScreenPlace => this.currentPlace();
    this.bridge.place = place;
    inject(DestroyRef).onDestroy(() => { if (this.bridge.place === place) this.bridge.place = null; });
  })();

  /** Opens a text another program made: its line in the notice has told what it had to. */
  protected async openOutside(row: OutsideRow): Promise<void> {
    await this.openPlace({ kind: row.place, id: row.id });
    this.outside.opened(row);
  }

  /** The whole list of what changed outside opens in the panel, which opens for it when it was folded. */
  protected listOutside(): void {
    this.outside.list();
    if (!this.panelOpen()) this.togglePanel();
  }

  protected async openViewRoot(id: string): Promise<void> {
    await this.store.openMentionRoot(id);
    if (this.store.roots.view()?.summary.id !== id) return;
    this.closeViewsForPlace();
  }

  protected openPublish(): void {
    const workId = this.store.work()?.id;
    const branch = this.store.current();
    if (!workId || !branch?.publishable || this.publication() || !this.store.work()?.installments) return;
    this.listen.stop();
    this.store.holdForPublish();
    this.publication.set({ workId, branch, outputsOnly: false });
  }

  protected openOutputs(): void {
    const workId = this.store.work()?.id;
    const branch = this.store.current();
    if (!workId || !branch?.publishable || this.publication()) return;
    this.listen.stop();
    this.store.holdForPublish();
    this.publication.set({ workId, branch, outputsOnly: true });
  }

  protected async openCycleClose(justPublished = false): Promise<void> {
    const target = this.closeTarget();
    if (!target) return;
    if (!justPublished && !await this.store.flushPending()) return;
    const current = this.closeTarget();
    if (!current || current.workId !== target.workId || current.branch.id !== target.branch.id) return;
    this.listen.stop();
    this.closeViews();
    this.closeReady.set(false);
    this.cycleClose.set({ ...current, justPublished });
  }

  private closeTarget(): { workId: string; branch: BranchView } | null {
    const workId = this.store.work()?.id;
    const branch = this.store.current();
    return workId && branch?.publishable && !this.cycleClose() ? { workId, branch } : null;
  }

  protected closePublish(): void {
    this.publication.set(null);
    this.store.releasePublish();
  }

  /** «Revisar», from what the publish dialog says is still open. */
  protected reviewInstead(): void {
    this.closePublish();
    this.shell.run('review');
  }
}

/** ⇧⌘F: «Buscar en toda la obra». */
function isSearchKey(event: KeyboardEvent): boolean {
  return event.metaKey && event.shiftKey && !event.altKey && !event.ctrlKey && event.key.toLowerCase() === 'f';
}

/** ⌘[ and ⌘]: back and forward. */
function isStepKey(event: KeyboardEvent): boolean {
  return event.metaKey && !event.shiftKey && !event.altKey && !event.ctrlKey && (event.key === '[' || event.key === ']');
}
