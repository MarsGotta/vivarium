import { ChangeDetectionStrategy, Component, DestroyRef, Injector, afterNextRender, computed, effect, inject, signal, untracked } from '@angular/core';
import { KiIcon, KiIconButton, KiKbd } from '@kimen/angular';
import { es } from '../../copy/es';
import type { BranchView, PlaceKind, RevealTarget, ReviewStage } from '../../engine/bindings';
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
import { NotebookStore } from '../../state/notebook.store';
import { ShellActions } from '../../state/shell-actions';
import { DraftStore } from '../../state/draft.store';
import { matchesShortcut } from '../../rules/dictation';
import type { AuthorPage as ShownPage, Place as ScreenPlace } from '../../rules/screen';
import { DocumentViewsStore, modeKey } from '../../state/document-views.store';
import { type Place, type ViewName, samePlace } from '../../rules/history';
import { ScreenHistory } from '../../state/screen-history';
import { DictationStore } from '../../state/dictation.store';
import { ChatStore } from '../../state/chat.store';
import { ListenStore } from '../../state/listen.store';
import { ReviewStore } from '../../state/review.store';
import { type PlaceRequest, WorkStore } from '../../state/work.store';
import { MapPanel } from '../../state/map-panel';
import { WorkspaceViews } from '../../state/workspace-views';
import { leaveField, questionOpen } from '../../shared/leave-field';
import { WorkMap } from '../maps';
import { WorkCalendar } from '../calendar';
import { WorkTimeline } from '../timeline';
import { MetricsPane } from '../metrics';
import { NotebookPane } from '../notebook';
import { RootDialogs, RootNameDialog, RootPane } from '../roots';
import { AuthorPage } from './author-page';
import { ColumnHandle } from './column-handle';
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
import { ReviewDialog } from './review-dialog';
import { StatusBar } from './status-bar';
import { TitleBar } from './title-bar';
import { Toast } from './toast';

/** The window width below which the panel folds by itself (PropModelo): the author may open it again over the text. */
const NARROW_WINDOW = '(max-width: 1199px)';

/** The workspace of an open work, as SinIA draws it: title bar, navigator, editor, panel and status bar. */
@Component({
  selector: 'vv-workspace',
  changeDetection: ChangeDetectionStrategy.OnPush,
  providers: [ListenStore, MetricsStore, DraftStore, ScreenHistory, WorkspaceViews, MapPanel],
  imports: [AuthorPage, BranchDialog, ColumnHandle, KiIcon, KiIconButton, KiKbd, MetricsPane, Toast, TitleBar, Navigator, EditorPane, Panel, StatusBar, ConflictDialog, PublicationDialogs, NotebookPane, RootPane, RootNameDialog, RootDialogs, ReviewDialog, WorkMap, WorkTimeline, RootsViews, WorkCalendar, CycleCloseScreen, DraftDialog, DictationPill],
  templateUrl: './workspace.html',
  styleUrl: './workspace.css',
  host: { '(document:keydown.escape)': 'leaveFocus($event)', '(document:keydown)': 'keydown($event)' },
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
  protected readonly drafts = inject(DraftStore);
  private readonly chat = inject(ChatStore);
  protected readonly review = inject(ReviewStore);
  private readonly views = inject(WorkspaceViews);
  protected readonly mapOpen = this.views.mapOpen;
  protected readonly mapScope = this.views.mapScope;
  protected readonly timelineOpen = this.views.timelineOpen;
  protected readonly calendarOpen = this.views.calendarOpen;
  protected readonly timelineScope = this.views.timelineScope;
  protected readonly canonOpen = this.views.canonOpen;
  protected readonly knowledgeOpen = this.views.knowledgeOpen;
  /** The panel the author opened on a place that starts without it goes away when the author goes somewhere else. */
  private readonly rootPanelReset = effect(() => {
    this.panelPlace();
    untracked(() => this.store.rootPanel.set(false));
  });
  /** The root card's «Abrir en el mapa» and the menus' «Ver en el mapa» open the map from wherever the author is. */
  private readonly mapRequested = effect(() => {
    if (this.store.mapRequest() && !untracked(this.mapOpen)) void this.toggleMap();
  });
  /** A root's «Canon» link, or any request for the lines a name speaks, opens the canon view. */
  private readonly canonRequested = effect(() => {
    if (this.store.canonRequest() !== null && !untracked(this.canonOpen)) void this.toggleCanon();
  });
  /** A place or a root the Settings window asked for opens here, in its work. */
  private readonly requestedOpen = effect(() => {
    const request = this.store.openRequest();
    if (!request || !this.store.work()) return;
    untracked(() => {
      this.store.openRequest.set(null);
      if ('passage' in request && request.byItself && this.covered() !== null) return;
      // The place asked for is where the author goes next: the cycle close standing over the work gives way, as «Atrás» does.
      this.cycleClose.set(null);
      void this.openAsked(request);
    });
  });
  /** Whatever opens a branch, a root or the notebook in the centre takes the place of a view that stood there. */
  private readonly placeKey = computed(() => [this.store.current()?.id, this.store.roots.view()?.summary.id, this.store.roots.notebookOpen(), this.store.roots.draft() !== null].join('|'));
  private readonly placeOpened = effect(() => {
    this.placeKey();
    untracked(() => {
      this.closeAuthorPages();
      if (this.viewOpen()) this.closeViews();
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
  /** What the buttons of the title bar do, and the macOS menu with them: both run the same handler. */
  private readonly actions = (() => {
    const when = (): boolean => !this.cycleClose() && !this.publication();
    const owned = [
      this.shell.register('publish', () => this.openPublish(), () => when() && this.store.current()?.publishable === true && this.store.current()?.status !== 'published'),
      this.shell.register('outputs', () => this.openOutputs(), () => when() && this.store.current()?.publishable === true),
      this.shell.register('close', () => void this.openCycleClose(), () => when() && this.closeTarget() !== null),
      this.shell.register('focus', () => this.enterFocus(), () => when() && !this.focused() && this.store.current() !== null && !this.store.roots.active() && !this.mapOpen() && !this.timelineOpen() && !this.canonOpen() && !this.knowledgeOpen() && !this.calendarOpen() && this.metrics.view() === null),
      this.shell.register('map', () => void this.toggleMap(), when),
      this.shell.register('metrics', () => this.toggleMetrics(), when),
      this.shell.register('reveal', () => void this.revealBranch(), () => when() && this.store.current() !== null && !this.store.roots.active()),
      this.shell.register('navigator', () => this.navigatorShown.set(!this.navigatorShown()), () => !this.focused()),
      this.shell.register('panel', () => this.togglePanel(), () => !this.focused()),
    ];
    inject(DestroyRef).onDestroy(() => owned.forEach((release) => release()));
  })();
  /** The way to the place the author is in, as the title bar draws it after the work: the section, then the element. */
  protected readonly trail = computed<readonly string[]>(() => {
    if (this.authorPage()) return this.authorTrail();
    // The views are named as the lateral names them (PropMapa, PropCronologia: «Raíces / Mapa»), and a chapter they are
    // narrowed to follows: «Mapa · Capítulo 5». Never «general». Canon adds the episode open in it (PropCanon).
    if (this.mapOpen()) return [es.roots.tab, this.scoped(es.maps.title, this.mapScope())];
    if (this.timelineOpen()) return [es.roots.tab, this.scoped(es.timeline.title, this.timelineScope())];
    if (this.canonOpen()) return [es.roots.tab, es.canon.crumb, ...(this.store.canonPlace() ? [this.store.canonPlace()] : [])];
    if (this.knowledgeOpen()) return [es.roots.tab, es.whoKnows.crumb];
    if (this.calendarOpen()) return [es.notebook.name, es.calendar.title];
    const metrics = this.metrics.view();
    if (metrics === 'roots') return [es.notebook.name, es.metrics.title];
    if (metrics === 'craft') return [es.notebook.name, es.metrics.title, es.metrics.craft];
    return this.writingTrail();
  });

  protected readonly navigatorShown = this.store.navigatorShown;
  protected readonly panelShown = this.store.panelShown;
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
  /** The window is covered by a question: the cycle close, the publish dialog or the outputs. */
  protected readonly covered = computed(() => (this.publication() || this.cycleClose() ? '' : null));
  private readonly voice = inject(VoiceStore);
  private readonly practice = inject(PracticeStore);
  private readonly rules = inject(RulesStore);
  private readonly pages = inject(AuthorPages);
  /** One of the author's own pages (voice, practice guide, preferences) stands in the centre: the lateral and the bar stay. */
  protected readonly authorPage = computed(() => this.voice.open() || this.practice.open() || this.rules.open());
  /** Preferencias and Topes belong to Tu voz, and the bar says so. */
  private authorTrail(): readonly string[] {
    return this.rules.open() && !this.practice.open() ? [es.voice.title, this.authorPageName()] : [this.authorPageName()];
  }

  /** The name of that page, for the bar. */
  private readonly authorPageName = computed(() => {
    if (this.practice.open()) return this.practice.document() === 'practiceLog' ? es.practice.log : es.practice.guide;
    if (this.rules.open()) return this.rules.page() === 'caps' ? es.caps.title : es.preferences.title;
    return es.voice.title;
  });
  /** A view of the work (map, timeline, calendar or metrics) stands in place of the writing row. */
  protected readonly viewOpen = computed(() => this.authorPage() || this.mapOpen() || this.timelineOpen() || this.canonOpen() || this.knowledgeOpen() || this.calendarOpen() || this.metrics.view() !== null);
  /** The lateral marks the place in the centre only: a view or a page over it takes the mark away from it. */
  private readonly centreTaken = effect(() => {
    const taken = this.viewOpen();
    untracked(() => this.views.centreTaken.set(taken));
  });
  /** Where the author is now, as «Atrás» remembers it: a view, the notebook, a root or the branch in the editor. */
  /** A view of the lateral opened over the author's page: the page gives way, as a view gives way to another. */
  private readonly viewOverPage = effect(() => {
    const view = this.mapOpen() || this.timelineOpen() || this.canonOpen() || this.knowledgeOpen() || this.calendarOpen() || this.metrics.view() !== null;
    if (view) untracked(() => this.closeAuthorPages());
  });
  /** The author's pages give way; the guide saves what was typed first, and stays with its notice when it cannot. */
  /** One of the author's pages opened over a view: the view gives way, so the two never share the centre. */
  private readonly pageOverView = effect(() => {
    if (!this.authorPage()) return;
    untracked(() => {
      if (this.mapOpen() || this.timelineOpen() || this.canonOpen() || this.knowledgeOpen() || this.calendarOpen() || this.metrics.view() !== null) this.closeViews();
    });
  });
  private closeAuthorPages(): void {
    if (this.authorPage()) void this.pages.closeAll();
  }
  private readonly openViewName = computed<ViewName | null>(() => {
    const flags: readonly [boolean, ViewName][] = [
      [this.mapOpen(), 'map'], [this.timelineOpen(), 'timeline'], [this.canonOpen(), 'canon'], [this.knowledgeOpen(), 'knowledge'], [this.calendarOpen(), 'calendar'],
    ];
    const metrics = this.metrics.view();
    return flags.find(([open]) => open)?.[1] ?? (metrics ? (metrics === 'craft' ? 'metrics-craft' : 'metrics-roots') : null);
  });
  private readonly place = computed<Place | null>(() => {
    const view = this.openViewName();
    if (view) return { kind: 'view', view };
    if (this.store.roots.notebookOpen()) return { kind: 'notebook' };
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
  protected readonly calendarWork = computed(() => (this.calendarOpen() ? this.store.work()?.id ?? null : null));

  private writingTrail(): readonly string[] {
    // The notebook is a place of its own: the trail must not keep the branch the author came from.
    const roots = this.store.roots;
    if (roots.notebookOpen()) return [es.notebook.name, ...this.notebookSectionTrail()];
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

  /** The way to the open branch, with the section its document belongs to ahead of it. */
  private branchTrail(): readonly string[] {
    const current = this.store.current();
    const kind = this.store.work()?.documents.find((document) => document.id === current?.id)?.kind;
    const trail = (current?.trail ?? []).filter((level): level is string => Boolean(level));
    // Semilla and Tono live in Raíces (PropDocumento: «Mareas / Raíces / Semilla»).
    if (kind === 'zeed' || kind === 'tone') return [es.roots.tab, ...trail];
    // The Escaleta heads Ramas (PropModelo): «Mareas / Ramas / Escaleta» (S42).
    if (kind === 'outline') return [es.navigator.tab, ...trail];
    return kind === 'whereWeAre' ? [es.notebook.name, ...trail] : trail;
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

  protected leaveFocus(event?: Event): void {
    if (!this.focused() || this.store.conflict()) return;
    event?.preventDefault();
    this.setFocus(false);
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
    if (event.metaKey && !event.shiftKey && !event.altKey && !event.ctrlKey && (event.key === '[' || event.key === ']')) {
      event.preventDefault();
      if (!event.repeat) void (event.key === '[' ? this.goBack() : this.goForward());
      return;
    }
    this.dictationShortcut(event);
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
      setTimeout(() => {
        this.walking -= 1;
        this.last = untracked(this.place) ?? this.last;
      }, 60);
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
      setTimeout(() => {
        this.walking -= 1;
        this.last = untracked(this.place) ?? this.last;
      }, 60);
    }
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
      await this.showView(target.view);
      return;
    }
    this.closeViews();
    if (target.kind === 'branch') await this.store.openBranch(target.id);
    else if (target.kind === 'root') await this.store.openMentionRoot(target.id);
    else await this.store.openNotebook();
  }

  private async showView(view: ViewName): Promise<void> {
    if (view === 'map') await this.toggleMap();
    else if (view === 'timeline') await this.toggleTimeline();
    else if (view === 'canon') await this.toggleCanon();
    else if (view === 'knowledge') await this.toggleKnowledge();
    else if (view === 'calendar') await this.toggleCalendar();
    else {
      this.toggleMetrics();
      this.metrics.view.set(view === 'metrics-craft' ? 'craft' : 'roots');
    }
  }

  private closeViews(): void {
    this.mapOpen.set(false);
    this.timelineOpen.set(false);
    this.canonOpen.set(false);
    this.knowledgeOpen.set(false);
    this.calendarOpen.set(false);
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
    this.mapOpen.set(false);
    this.timelineOpen.set(false);
    this.canonOpen.set(false);
    this.knowledgeOpen.set(false);
    this.calendarOpen.set(false);
    this.metrics.view.set(null);
    const current = this.store.current();
    const roots = this.store.roots;
    if (roots.active() && current) void this.store.openBranch(current.id);
    else if (!current && this.store.resume()) this.store.follow();
    // A work with no part open yet: the root or the Cuaderno closes, once what was typed in it is saved.
    else if (!current && (roots.view() !== null || roots.notebookOpen()) && roots.draft() === null) void this.store.enterRoots(async () => roots.leave());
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

  /** The panel's toggle: on a place that starts without the panel it opens it there only; elsewhere it is the author's choice. */
  protected togglePanel(): void {
    if (this.panelFolds()) this.store.rootPanel.set(!this.panelOpen());
    else this.panelShown.set(!this.panelShown());
  }

  /** Whether the bar's «⋯» is the place's own: what is open is not a part of the tree, whose «⋯» holds the cycle's actions. */
  protected readonly placeMore = computed(() => this.cycleClose() === null && !(!this.viewOpen() && !this.store.roots.active() && this.store.current()?.publishable === true));

  /** «Mostrar en el Finder» of the bar's «⋯»: the file of what is open, or the folder of the work (or of the space, for the author's pages). */
  protected revealPlace(): void {
    const workId = this.store.work()?.id;
    if (!workId) return;
    void this.engine.revealInFinder(this.revealTarget(workId)).catch(() => undefined);
  }

  private revealTarget(workId: string): RevealTarget {
    if (this.authorPage()) return { kind: 'space' };
    if (this.viewOpen() || this.store.roots.notebookOpen()) return { kind: 'work', workId };
    const root = this.store.roots.view()?.summary.id;
    if (root && this.store.roots.active()) return { kind: 'root', workId, rootId: root };
    const branchId = this.store.current()?.id;
    return branchId ? { kind: 'branch', workId, branchId } : { kind: 'work', workId };
  }

  /** Whether a root's page is open, which gives the bar its own two actions. */
  protected readonly rootOpen = computed(() => this.store.roots.view() !== null && !this.store.roots.draft() && !this.viewOpen());

  /** Whether a page of one section of the Cuaderno is open, which gives the bar its «Nueva entrada». */
  protected readonly notebookPage = computed(() => this.store.roots.notebookOpen() && this.store.roots.notebookSection() !== null && !this.viewOpen());
  private readonly notebook = inject(NotebookStore);

  protected newNotebookEntry(): void {
    this.notebook.startEntry(this.store.roots.notebookSection());
  }

  protected showRootOnMap(): void {
    const id = this.store.roots.view()?.summary.id;
    if (id) this.store.showOnMap(id);
  }

  protected askAboutRoot(): void {
    const name = this.store.roots.view()?.summary.name;
    if (name) this.chat.askAboutRoot(name);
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

  protected async toggleMap(): Promise<void> {
    if (this.mapOpen()) {
      this.mapOpen.set(false);
      return;
    }
    if (!await this.store.flushPending()) return;
    this.listen.stop();
    this.metrics.view.set(null);
    this.timelineOpen.set(false);
    this.canonOpen.set(false);
    this.knowledgeOpen.set(false);
    this.calendarOpen.set(false);
    this.mapScope.set('');
    this.mapOpen.set(true);
  }

  protected async toggleTimeline(): Promise<void> {
    if (this.timelineOpen()) {
      this.timelineOpen.set(false);
      return;
    }
    if (!await this.store.flushPending()) return;
    this.listen.stop();
    this.metrics.view.set(null);
    this.mapOpen.set(false);
    this.canonOpen.set(false);
    this.knowledgeOpen.set(false);
    this.calendarOpen.set(false);
    this.timelineScope.set('');
    this.timelineOpen.set(true);
  }

  /** A part chosen on the timeline opens in the editor. */
  protected async openTimelinePart(id: string): Promise<void> {
    await this.store.openBranch(id);
    if (this.store.current()?.id === id) this.timelineOpen.set(false);
  }

  protected async toggleCanon(): Promise<void> {
    if (this.canonOpen()) {
      this.canonOpen.set(false);
    this.knowledgeOpen.set(false);
      return;
    }
    if (!await this.store.flushPending()) return;
    this.listen.stop();
    this.metrics.view.set(null);
    this.mapOpen.set(false);
    this.timelineOpen.set(false);
    this.calendarOpen.set(false);
    this.knowledgeOpen.set(false);
    this.canonOpen.set(true);
  }

  protected async toggleKnowledge(): Promise<void> {
    if (this.knowledgeOpen()) {
      this.knowledgeOpen.set(false);
      return;
    }
    if (!await this.store.flushPending()) return;
    this.listen.stop();
    this.metrics.view.set(null);
    this.mapOpen.set(false);
    this.timelineOpen.set(false);
    this.canonOpen.set(false);
    this.calendarOpen.set(false);
    this.knowledgeOpen.set(true);
  }

  protected async toggleCalendar(): Promise<void> {
    if (this.calendarOpen()) {
      this.calendarOpen.set(false);
      return;
    }
    if (!await this.store.flushPending()) return;
    this.listen.stop();
    this.metrics.view.set(null);
    this.mapOpen.set(false);
    this.timelineOpen.set(false);
    this.canonOpen.set(false);
    this.knowledgeOpen.set(false);
    this.calendarOpen.set(true);
  }

  /** A part chosen on the calendar opens in the editor. */
  protected async openCalendarPart(id: string): Promise<void> {
    await this.store.openBranch(id);
    if (this.store.current()?.id === id) this.calendarOpen.set(false);
  }

  protected toggleMetrics(): void {
    this.listen.stop();
    this.mapOpen.set(false);
    this.timelineOpen.set(false);
    this.canonOpen.set(false);
    this.knowledgeOpen.set(false);
    this.calendarOpen.set(false);
    this.metrics.toggle();
  }

  /** A part, a document or a note of the notebook that the Settings window asked for opens over any view. */
  protected async openPlace(place: { kind: PlaceKind; id: string }): Promise<void> {
    if (place.kind === 'root') return this.openViewRoot(place.id);
    if (place.kind === 'entry') await this.store.openNotebook(place.id);
    else await this.store.openBranch(place.id);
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
    const beside = this.panelOpen();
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
      view: this.openViewName(),
      notebook: roots.notebookOpen(),
      root: roots.view()?.summary.id ?? null,
      newRoot: roots.draft() !== null,
      branch: current,
      document: this.store.work()?.documents.find((document) => document.id === current)?.kind ?? null,
    };
  }

  private authorPageShown(): ShownPage | null {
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

  protected async openViewRoot(id: string): Promise<void> {
    await this.store.openMentionRoot(id);
    if (this.store.roots.view()?.summary.id !== id) return;
    this.closeViewsForPlace();
  }

  protected openPublish(): void {
    const workId = this.store.work()?.id;
    const branch = this.store.current();
    if (!workId || !branch?.publishable || this.publication()) return;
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
}
