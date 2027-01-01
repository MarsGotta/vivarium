import { ChangeDetectionStrategy, Component, DestroyRef, Injector, afterNextRender, computed, effect, inject, signal, untracked, viewChild } from '@angular/core';
import { KiIcon, KiIconButton } from '@kimen/angular';
import { es } from '../../copy/es';
import type { BranchView, MentionRow, PlaceKind, RevealTarget, ReviewStage } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { BranchDialogs } from '../../state/tree/branch-dialogs';
import { AuthorPages } from '../../state/shell/author-pages';
import { PracticeStore } from '../../state/voice/practice.store';
import { RulesStore } from '../../state/voice/rules.store';
import { VoiceStore } from '../../state/voice/voice.store';
import { LayoutStore } from '../../state/shell/layout.store';
import { SpaceStore } from '../../state/library/space.store';
import { EditorBridge } from '../../state/writing/editor-bridge';
import { MetricsStore } from '../../state/story/metrics.store';
import { BookRequest } from '../../state/publishing/book.store';
import { NotebookStore } from '../../state/notebook/notebook.store';
import { ShellActions } from '../../state/shell/shell-actions';
import { DraftStore } from '../../state/writing/draft.store';
import { matchesShortcut } from '../../rules/language/dictation';
import { isTalkKey, isWindowKey } from '../../rules/team/focus';
import type { AuthorPage as ShownPage, CentreView, OnScreen } from '../../rules/shell/screen';
import { DocumentViewsStore, modeKey } from '../../state/documents/document-views.store';
import { type Place, type ViewName, samePlace } from '../../rules/shell/history';
import { ScreenHistory } from '../../state/shell/screen-history';
import { DictationStore } from '../../state/language/dictation.store';
import { ChatList } from '../../state/team/chat-list';
import { ChatStore } from '../../state/team/chat.store';
import { ListenStore } from '../../state/language/listen.store';
import { RootStore } from '../../state/roots/root.store';
import { type PlaceRequest, WorkStore } from '../../state/writing/work.store';
import { VisitStore } from '../../state/writing/visit.store';
import { WorkspaceStore } from '../../state/shell/workspace.store';
import { EditorSessionStore } from '../../state/writing/editor-session.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';
import { ResumeStore } from '../../state/writing/resume.store';
import { MapPanel } from '../../state/shell/map-panel';
import { SearchStore } from '../../state/search/search.store';
import { SearchStrip, SearchView } from '../search';
import { searchJourney } from './search-journey';
import { CommentsStore } from '../../state/review/comments.store';
import { ApprovalStore } from '../../state/publishing/approval.store';
import { ViewMemory } from '../../state/shell/view-memory';
import { WorkViewsStore } from '../../state/story/work-views.store';
import { CentreStore } from '../../state/shell/centre.store';
import { leaveField, questionOpen } from '../../rules/leave-field';
import { PLACE_OF_VIEW, BranchDialog, Navigator } from '../tree';
import { TreeSettingsView } from '../library';
import { TreeSettingsRequest } from '../../state/library/tree-settings.request';
import { PlaceWait } from './place-wait';
import { FocusAssistant } from '../team';
import { StoryViews } from '../story';
import { CalendarView, PublicationDialogs } from '../publishing';
import type { PartTarget } from '../../rules/story/metrics-board';
import { NotebookPane } from '../notebook';
import { RootDialogs, RootNameDialog, RootPane, AddToRootHost, TemplateDialogs, TemplatesPage } from '../roots';
import { AuthorPage } from './author-page';
import { CloudFoot } from '../cloud';
import { CloudStore } from '../../state/cloud/cloud.store';
import { ColumnHandle } from './column-handle';
import { ColumnsRoom } from './columns-room';
import { WorkCanon } from '../material';
import { CycleCloseScreen } from '../review';
import { ConflictDialog, DraftDialog, EditorPane } from '../writing';
import { DictationPill } from './dictation-pill';
import { Panel } from './panel';
import { StatusBar } from './status-bar';
import { TitleBar } from './title-bar';
import { OutsideCard } from '../outside';
import { OutsideStore } from '../../state/writing/outside.store';
import type { OutsideRow } from '../../rules/writing/outside-files';
import { WholeChat } from './whole-chat';

/** The window width below which the panel folds by itself (PropModelo): the author may open it again over the text. */
const NARROW_WINDOW = '(max-width: 1199px)';

/** The workspace of an open work, as SinIA draws it: title bar, navigator, editor, panel and status bar. */
import { TemplatesStore } from '../../state/roots/templates.store';

import { CloseStore } from '../../state/review/close.store';
@Component({
  selector: 'vv-workspace',
  changeDetection: ChangeDetectionStrategy.OnPush,
  providers: [ListenStore, MetricsStore, DraftStore, ScreenHistory, MapPanel, SearchStore],
  imports: [SearchStrip, SearchView, AddToRootHost, WholeChat, FocusAssistant, PlaceWait, AuthorPage, BranchDialog, ColumnHandle, ColumnsRoom, KiIcon, KiIconButton, TitleBar, Navigator, EditorPane, Panel, StatusBar, ConflictDialog, PublicationDialogs, NotebookPane, RootPane, RootNameDialog, RootDialogs, StoryViews, WorkCanon, CalendarView, CycleCloseScreen, DraftDialog, DictationPill, OutsideCard, TemplateDialogs, TemplatesPage, CloudFoot, TreeSettingsView],
  templateUrl: './workspace.html',
  styleUrl: './workspace.css',
  host: { '(document:keydown)': 'keydown($event)' },
})
export class Workspace {
  protected readonly layout = inject(LayoutStore);

  constructor() {
    // The widths the author gave the side columns come back with the workspace.
    void this.layout.load();
    inject(DestroyRef).onDestroy(() => this.centre.uncover());
    this.openSettingsAsked();
    this.foldRootPanel();
    this.followKnowledgeRequest();
    this.followOpenRequest();
    this.followPlaceOpened();
    this.registerActions();
    this.followWindowWidth();
    this.foldForDocument();
    this.recordPlaces();
    this.quietWhenCovered();
    this.endFocusAway();
    this.returnWindowButtons();
    this.openPanelForMap();
    effect(() => this.mapPanel.shown.set(this.panelOpen()));
    this.shareScreen();
  }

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
  private readonly closing = inject(CloseStore);

  protected readonly runClose = async (workId: string, branchId: string, prepared: boolean): Promise<ReviewStage> => {
    const run = this.closeRuns.get(branchId);
    if (run) return run;
    if (prepared) return 'done';
    const started = this.closing.run(workId, branchId).finally(() => this.closeRuns.delete(branchId));
    this.closeRuns.set(branchId, started);
    return started;
  };

  private readonly dictation = inject(DictationStore);
  protected readonly listen = inject(ListenStore);
  protected readonly store = inject(WorkStore);
  protected readonly visit = inject(VisitStore);
  private readonly resume = inject(ResumeStore);
  private readonly workspace = inject(WorkspaceStore);
  protected readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  protected readonly roots = inject(RootStore);
  protected readonly outside = inject(OutsideStore);
  protected readonly drafts = inject(DraftStore);
  protected readonly chat = inject(ChatStore);
  protected readonly centre = inject(CentreStore);
  protected readonly workViews = inject(WorkViewsStore);
  private readonly treeSettings = inject(TreeSettingsRequest);

  /** The card asked for the settings of the work that has just opened. */
  private openSettingsAsked(): void {
    effect(() => {
      const asked = this.treeSettings.workId();
      if (!asked || this.openWork.id() !== asked) return;
      untracked(() => {
        this.treeSettings.workId.set(null);
        void this.openView('tree-settings');
      });
    });
  }

  /** The chat at the whole window, which every place that shows the conversation knows of. */
  protected readonly chatOpen = this.chat.whole;
  private readonly chatList = inject(ChatList);
  /** Where she was when the chat took the window. */
  private under: { readonly view: Place | null; readonly key: string } | null = null;

  /** The panel the author opened on a place that starts without it goes away when the author goes somewhere else. */
  private foldRootPanel(): void {
    effect(() => {
      this.panelPlace();
      untracked(() => this.workspace.showRootPanel(false));
    });
  }

  /** «Añadir material…»: the material comes to the centre with its box asked for. */
  private async addMaterial(): Promise<void> {
    if (this.centre.view() !== 'canon') await this.centre.goTo({ kind: 'view', view: 'canon' });
    this.workViews.adding.set(true);
  }

  /** An old note about who knows what is read in Quién sabe qué, wherever she asked for it from. */
  private followKnowledgeRequest(): void {
    effect(() => {
      if (this.store.knowledgeRequest() !== null && untracked(this.centre.view) !== 'knowledge') void this.centre.goTo({ kind: 'view', view: 'knowledge' });
    });
  }

  /** A place or a root the Settings window asked for opens here, in its work. */
  private followOpenRequest(): void {
    effect(() => {
      const request = this.store.openRequest();
      if (!request || !this.openWork.work()) return;
      untracked(() => {
        this.store.placeTaken();
        if ('passage' in request && request.byItself && (this.covered() !== null || this.cycleClose())) return;
        // The place asked for is where the author goes next: the cycle close standing over the work gives way, as «Atrás» does.
        if (this.cycleClose()) this.centre.uncover();
        void this.openAsked(request);
      });
    });
  }

  private templatesKey(): string | null {
    const shown = this.roots.templates();
    return shown ? `templates:${shown.editing ?? ''}` : null;
  }
  private readonly templates = inject(TemplatesStore);
  /** Whatever opens a branch, a root or the notebook in the centre takes the place of a view that stood there. */
  private readonly placeKey = computed(() => [this.session.loaded()?.opening, this.roots.view()?.summary.id, this.roots.notebookOpen(), this.roots.draft() !== null, this.templatesKey()].join('|'));

  private followPlaceOpened(): void {
    effect(() => {
      const key = this.placeKey();
      untracked(() => {
        // A change she accepts in the chat may open the part it is for, and goes back to the one she had.
        if (this.chatOpen() && (this.chat.busy() || key === this.under?.key)) return;
        this.closeAuthorPages();
        // The close of the cycle of the very part that opened stays: opening the part is how it was reached.
        // A change of levels may take the open text away: «Ajustes del árbol», where it was asked for, stays.
        const kept = this.centre.view() === 'tree-settings' && !this.session.current();
        if (this.viewOpen() && !this.centre.closingCurrent() && !kept) this.centre.uncover();
      });
    });
  }

  protected readonly title = computed(() => (this.authorPage() ? this.space() : this.openWork.work()?.title ?? ''));
  private readonly spaces = inject(SpaceStore);
  /** The space's name: the space keeps none of its own (vivarium.yml is empty), so it is the name of its folder. */
  protected readonly space = computed(() => {
    const status = this.spaces.status();
    return status?.kind === 'space' ? status.folder : '';
  });
  private readonly shell = inject(ShellActions);
  private readonly book = inject(BookRequest);

  /** What the buttons of the title bar do, and the macOS menu with them: both run the same handler. */
  private registerActions(): void {
    const when = (): boolean => !this.cycleClose() && !this.publication();
    const owned = [
      // The place of «Marcar como publicada» is «Aprobar»'s in a work that comes out together.
      this.shell.register('publish', () => void this.publishOrApprove(), () => when() && this.canPublishOrApprove()),
      this.shell.register('outputs', () => this.openPublication(true), () => when() && this.session.current()?.publishable === true),
      this.shell.register('close', () => void this.openCycleClose(), () => when() && this.closeTarget() !== null),
      this.shell.register('focus', () => this.enterFocus(), () => when() && !this.focused() && this.session.current() !== null && !this.roots.active() && !this.viewOpen()),
      this.shell.register('addMaterial', () => void this.addMaterial(), () => when() && this.openWork.work() !== null),
      this.shell.register('treeSettings', () => void this.openView('tree-settings'), () => when() && this.openWork.work() !== null),
      this.shell.register('publishWork', () => this.book.workId.set(this.openWork.id() ?? null), () => when() && this.openWork.work() !== null),
      this.shell.register('map', () => void this.centre.toggle('map'), () => !this.publication()),
      this.shell.register('chat', () => this.toggleChat(), () => !this.publication() && this.openWork.work() !== null),
      this.shell.register('metrics', () => void this.centre.toggle('metrics-roots'), () => !this.publication()),
      this.shell.register('reveal', () => this.revealBranch(), () => when() && this.session.current() !== null && !this.roots.active()),
      // The bar's own «Mostrar en el Finder», of whatever is in the centre; the menu's is of a part.
      this.shell.register('revealPlace', () => this.revealPlace()),
      this.shell.register('navigator', () => this.toggleLateral(), () => !this.focused()),
      this.shell.register('panel', () => this.togglePanel(), () => !this.focused()),
      this.shell.register('search', () => this.openSearch(), () => !this.publication() && this.openWork.work() !== null),
    ];
    inject(DestroyRef).onDestroy(() => owned.forEach((release) => release()));
    this.workViews.opener = (view) => void this.openView(PLACE_OF_VIEW[view]);
  }

  /** The way to the place the author is in, as the title bar draws it after the work: the section, then the element. */
  protected readonly trail = computed<readonly string[]>(() => {
    if (this.authorPage()) return this.authorTrail();
    const closing = this.cycleClose()?.branch;
    if (closing) return [es.cycleClose.crumb, [closing.trail.at(-2), closing.label].filter(Boolean).join(es.titleBar.crumbSeparator)];
    const view = this.centre.view();
    return view ? this.viewTrail(view) : this.writingTrail();
  });
  /**
   * The map, the metrics and the views of the Árbol stand by their own name (PropBarra). The chapter the timeline is narrowed
   * to follows its name; the map's is told by the picker under the bar. The material adds what is open in it.
   */
  private viewTrail(view: ViewName): readonly string[] {
    const place = this.workspace.canonPlace();
    switch (view) {
      case 'map':
        return [es.maps.title];
      case 'timeline':
        return [this.scoped(es.timeline.title, this.centre.scope())];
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

  protected readonly navigatorShown = this.workspace.navigatorShown;
  protected readonly panelShown = this.workspace.panelShown;
  /** The lateral gives its place to the list of conversations while the chat takes the window: the bar's toggle is for what is there. */
  protected readonly navigatorHidden = computed(() => this.focused() || this.chatOpen() || !this.navigatorShown());
  protected readonly lateralShown = computed(() => (this.chatOpen() ? this.chatList.shown() : this.navigatorShown()));

  protected toggleLateral(): void {
    if (this.chatOpen()) this.chatList.toggle();
    else this.workspace.showNavigator(!this.navigatorShown());
  }

  /** The panel folds by itself only below 1200 points. */
  private followWindowWidth(): void {
    const query = window.matchMedia(NARROW_WINDOW);
    const apply = (narrow: boolean): void => this.workspace.foldPanel('window', narrow);
    const listener = (event: MediaQueryListEvent): void => apply(event.matches);
    apply(query.matches);
    query.addEventListener('change', listener);
    inject(DestroyRef).onDestroy(() => query.removeEventListener('change', listener));
  }

  /** A document of the work is open in the editor (Semilla, Tono, Escaleta, Dónde estamos): the panel opens folded then, as Documento draws it. */
  private readonly documentOpen = computed(() => {
    const id = this.session.current()?.id;
    return id !== undefined && !this.roots.active() && (this.openWork.work()?.documents ?? []).some((document) => document.id === id);
  });

  private foldForDocument(): void {
    effect(() => {
      const document = this.documentOpen();
      untracked(() => this.workspace.foldPanel('document', document));
    });
  }

  protected readonly cycleClose = this.centre.closing;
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
  protected readonly authorPage = this.pages.open;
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
  /** Something stands in the centre in place of the writing: a view of the work, its close or a page of the author's. */
  protected readonly viewOpen = computed(() => this.authorPage() || this.centre.covered());
  /** The author's pages give way; the guide saves what was typed first, and stays with its notice when it cannot. */
  private closeAuthorPages(): void {
    if (this.authorPage()) void this.pages.closeAll();
  }
  private last: Place | null = null;
  /** While «Atrás» moves the author, the places it passes through are not new ones to remember. */
  private walking = 0;
  private moving = false;

  private recordPlaces(): void {
    effect(() => {
      const now = this.centre.place();
      untracked(() => {
        if (this.walking === 0 && this.last && now && !samePlace(this.last, now)) {
          this.history.note(this.last);
          this.history.clearAhead();
        }
        if (now) this.last = now;
      });
    });
  }

  protected readonly search = searchJourney({
    place: this.centre.place,
    focused: computed(() => this.focused()),
    openPage: () => this.centre.goTo({ kind: 'view', view: 'search' }),
    openRoot: (id) => this.openViewRoot(id),
    openChat: async () => {
      if (!this.chatOpen()) await this.openChat();
    },
    openKnowledge: async () => {
      if (this.centre.view() !== 'knowledge') await this.centre.goTo({ kind: 'view', view: 'knowledge' });
    },
    openMaterial: async (document, line) => {
      await this.centre.goTo({ kind: 'view', view: 'canon', lines: { document, line } });
    },
    closeViews: () => this.closeViewsForPlace(),
    focus: (on) => this.setFocus(on),
    passing: (move) => this.passing(move),
  });
  protected readonly calendarWork = computed(() => (this.centre.view() === 'calendar' ? this.openWork.id() ?? null : null));

  private writingTrail(): readonly string[] {
    // The notebook is a place of its own: the trail must not keep the branch the author came from.
    const roots = this.roots;
    if (roots.notebookOpen()) return [es.notebook.name, ...this.notebookSectionTrail()];
    if (roots.templates()) return [es.roots.tab, es.templates.title, ...(this.templates.edited() ? [this.templates.edited()?.title ?? ''] : [])];
    return roots.view() || roots.draft() ? this.rootTrail() : this.branchTrail();
  }

  /** The name of the section the Cuaderno is open at, when it is open at one. */
  private notebookSectionTrail(): readonly string[] {
    const kind = this.roots.notebookSection();
    const known = es.notebook.sections as Record<string, { name: string } | undefined>;
    return kind ? [known[kind]?.name ?? kind] : [];
  }

  /** Raíces, the type, then the root: the way to the root card that is open. */
  private rootTrail(): readonly string[] {
    const roots = this.roots;
    const view = roots.view();
    return [es.roots.tab, roots.type()?.plural ?? view?.summary.typeId ?? '', view?.summary.name ?? es.roots.menu].filter(Boolean);
  }

  /** The way to the open branch; a page of the Árbol belongs to the whole work, so its name follows it at once. */
  private branchTrail(): readonly string[] {
    return (this.session.current()?.trail ?? []).filter((level): level is string => Boolean(level));
  }

  private scoped(view: string, scope: string): string {
    return scope ? `${view}${es.titleBar.crumbSeparator}${scope}` : view;
  }

  /** «Mostrar en el Finder» of the macOS menu: the file of the branch that is open, which the engine resolves. */
  private revealBranch(): void {
    const workId = this.openWork.id();
    const branchId = this.session.current()?.id;
    if (workId && branchId) this.reveal({ kind: 'branch', workId, branchId });
  }

  private reveal(target: RevealTarget): void {
    void this.engine.revealInFinder(target).catch(() => undefined);
  }

  protected enterFocus(): void {
    if (this.resume.offered()) this.resume.follow();
    this.listen.stop();
    this.setFocus(true);
  }

  protected leaveFocus(): void {
    if (this.focused() && !this.session.conflict()) this.setFocus(false);
  }

  /** «Abrir en el panel, fuera del modo foco»: the same conversation, where the panel shows it. */
  protected openInPanel(): void {
    this.setFocus(false);
    this.chat.compose();
  }

  /** Nothing is read out under what takes the centre. */
  private quietWhenCovered(): void {
    effect(() => {
      if (this.centre.view() !== null || this.centre.closing() !== null) untracked(() => this.listen.stop());
    });
  }

  /** Focus is for the writing: when the centre leaves the editor for a view, a page, a root or the Cuaderno, it ends. */
  private endFocusAway(): void {
    effect(() => {
      const away = this.viewOpen() || this.roots.active() || this.session.current() === null;
      if (away && this.focused()) untracked(() => this.endFocus());
    });
  }

  /** Leaving the work in focus mode gives the window its buttons back. */
  private returnWindowButtons(): void {
    inject(DestroyRef).onDestroy(() => {
      if (this.focused()) void this.engine.setFocusChrome(false).catch(() => undefined);
    });
  }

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
      this.centre.uncover();
      return;
    }
    this.moving = true;
    this.walking += 1;
    // Trying a place that is no longer there closes the view she is in: one level up is counted from here.
    const here = this.centre.place();
    try {
      if (await this.restoreBack()) return;
      if (here?.kind === 'branch' || here === null) void this.close();
      else this.centre.backToText();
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
      // Trying a place that is gone takes away the view she is in: where she leaves from is read before.
      const here = this.centre.place();
      let target = this.history.takeAhead(here);
      while (target && !await this.tryRestore(target)) target = this.history.takeAhead(here, true);
    } finally {
      this.moving = false;
      this.arrive();
    }
  }

  /** The walk ends once the screen it led to is drawn: what the author opens from then on is somewhere new. */
  private arrive(): void {
    afterNextRender(() => {
      this.walking -= 1;
      this.last = untracked(this.centre.place) ?? this.last;
    }, { injector: this.injector });
  }

  /** Goes back to the newest remembered place that is still there; false when none is left. */
  private async restoreBack(): Promise<boolean> {
    const here = this.centre.place();
    let target = this.history.take(here);
    while (target && !await this.tryRestore(target)) target = this.history.take(here, true);
    return target !== null;
  }

  /** Goes to a remembered place; false when it is gone (deleted or archived since), so the next one is tried. */
  private async tryRestore(target: Place): Promise<boolean> {
    if (target.kind === 'view') {
      // Going back to a view finds it with what was chosen in it; opening it anew does not.
      const kept = this.viewMemory.recall(target.view);
      await this.showView(target.view);
      this.viewMemory.keep(target.view, kept);
      return true;
    }
    if (!await this.centre.goTo(target)) return false;
    this.search.returned(target);
    return true;
  }

  /** The chat also keeps where it was opened from, so it is not opened as the other views are. */
  private async showView(view: ViewName): Promise<void> {
    if (view === 'chat') await this.openChat();
    else await this.centre.goTo({ kind: 'view', view });
  }

  /** Back to the library: no page of the author is left over it. */
  protected async close(): Promise<void> {
    if (!await this.pages.closeAll()) return;
    await this.visit.closeWork();
  }

  /**
   * The places that open with the panel folded, as their boards draw them (Raiz, Cuaderno, Cronologia,
   * Canon, the author's pages): every view but the map, a root's card and the Cuaderno. The panel shows there only once
   * the author opens it, with its toggle or by asking the AI about a root. The writing and the map keep it as the author left it.
   */
  private readonly panelFolds = computed(() => (this.viewOpen() ? this.centre.view() !== 'map' : this.roots.active()));
  /** Where the author is, for the panel opened on a place that starts without it. */
  private readonly panelPlace = computed(() => `${this.centre.view() ?? ''}|${this.authorPage()}|${this.placeKey()}`);
  protected readonly panelAllowed = computed(() => !this.panelFolds() || this.workspace.rootPanel());
  /** Whether the panel is on screen: its toggle in the bar shows pressed only then. */
  protected readonly panelOpen = computed(() => this.panelAllowed() && !this.focused() && this.listen.session() === null && (this.panelFolds() ? this.workspace.rootPanel() : this.panelShown()));

  private readonly viewMemory = inject(ViewMemory);
  private readonly panelComments = inject(CommentsStore);
  protected readonly approval = inject(ApprovalStore);
  private readonly mapPanel = inject(MapPanel);

  /** What the author chooses on the map shows in the panel, which opens for it when it was folded. */
  private openPanelForMap(): void {
    effect(() => {
      const asked = this.mapPanel.asked();
      if (asked) untracked(() => this.workspace.showPanel(true));
    });
  }

  /** The panel's toggle: on a place that starts without the panel it opens it there only; elsewhere it is the author's choice. */
  protected togglePanel(): void {
    if (this.chatOpen()) return void this.leaveChat();
    if (this.panelFolds()) this.workspace.showRootPanel(!this.panelOpen());
    else this.workspace.showPanel(!this.panelShown());
  }

  /** Whether the bar's «⋯» is the place's own: what is open is not a part of the tree, whose «⋯» holds the cycle's actions. */
  protected readonly placeMore = computed(() => this.viewOpen() || this.roots.active() || this.session.current()?.publishable !== true);

  /** «Mostrar en el Finder» of the bar's «⋯»: the file of what is open, or the folder of the work (or of the space, for the author's pages). */
  private revealPlace(): void {
    const workId = this.openWork.id();
    if (workId) this.reveal(this.revealTarget(workId));
  }

  private ofWholeWork(): boolean {
    return this.roots.notebookOpen() || this.roots.templates() !== null;
  }

  private revealTarget(workId: string): RevealTarget {
    if (this.authorPage()) return { kind: 'space' };
    if ((this.viewOpen() && !this.cycleClose()) || this.ofWholeWork()) return { kind: 'work', workId };
    const root = this.roots.view()?.summary.id;
    if (root && this.roots.active()) return { kind: 'root', workId, rootId: root };
    const branchId = this.session.current()?.id;
    return branchId ? { kind: 'branch', workId, branchId } : { kind: 'work', workId };
  }

  /** Whether a root's page is open, which gives the bar its own two actions. */
  protected readonly rootOpen = computed(() => this.roots.view() !== null && !this.roots.draft() && !this.viewOpen());

  /** Whether a page of one section of the Cuaderno is open, which gives the bar its «Nueva entrada». */
  // Decisiones writes a new one at its top and Revisiones notes them by itself: only a kit's own sections have «Nueva entrada» in the bar.
  protected readonly notebookPage = computed(() => this.roots.notebookOpen() && !['decision', 'revision', 'note', null].includes(this.roots.notebookSection()) && !this.viewOpen());
  private readonly notebook = inject(NotebookStore);

  protected newNotebookEntry(): void {
    this.notebook.startEntry(this.roots.notebookSection());
  }

  /** Whether the bar offers how a document is seen: a page of the Árbol in the editor, or the practice guide. */
  protected readonly documentShown = computed(() => {
    if (this.practice.open()) return true;
    return this.documentOpen() && !this.viewOpen() && this.session.reading() === null && this.listen.session() === null;
  });

  /** «Preguntar a la IA» of the bar: the chat opens with the open root or document named in it. Nothing is sent. */
  protected askAboutPlace(): void {
    const roots = this.roots;
    const name = this.practice.open() ? this.authorPageName() : (roots.active() ? roots.view()?.summary.name : this.session.current()?.label);
    if (!name) return;
    this.chat.askAboutRoot(name);
    if (!this.panelFolds()) this.workspace.showPanel(true);
  }

  /** The lateral's entries for the views: each opens its view in the centre, or stays on it when it is open already. */
  protected async openView(view: ViewName): Promise<void> {
    if (this.centre.view() === view) return;
    await this.showView(view);
  }

  /** What the lateral opened in the centre stands in place of any view that was there. */
  protected closeViewsForPlace(): void {
    this.closeAuthorPages();
    this.centre.uncover();
  }

  /** «Ampliar el chat a toda la ventana» of the panel, and ⇧⌘J from anywhere; pressed again, the conversation goes back to the panel. */
  protected toggleChat(): void {
    if (questionOpen()) return;
    void (this.chatOpen() ? this.leaveChat() : this.openChat());
  }

  private async openChat(): Promise<void> {
    const [place, key] = [this.centre.place(), this.placeKey()];
    await this.centre.goTo({ kind: 'view', view: 'chat' });
    this.under = { view: place?.kind === 'view' ? place : null, key };
    this.chat.memoryOpen.set(false);
    this.panelComments.showTab('chat');
  }

  /** Back to the place she was in, with the conversation in the panel beside it; with none, to Dónde estamos. */
  protected async leaveChat(): Promise<void> {
    const view = this.under?.view;
    this.centre.uncover();
    if (view) await this.tryRestore(view);
    else if (this.centre.place() === null) await this.openWhereWeAre();
    afterNextRender(() => {
      this.keepPanel();
      this.chat.resumed.update((times) => times + 1);
    }, { injector: this.injector });
  }

  private async openWhereWeAre(): Promise<void> {
    const page = this.openWork.work()?.documents.find((document) => document.kind === 'whereWeAre');
    if (page) await this.store.openBranch(page.id);
  }

  /** A part chosen on the timeline opens in the editor. */
  protected async openTimelinePart(id: string): Promise<void> {
    await this.store.openBranch(id);
    if (this.session.current()?.id === id) this.centre.uncover();
  }

  protected async openTimelineMention(row: MentionRow): Promise<void> {
    await this.store.openMentionBranch(row);
    if (this.session.current()?.id === row.branchId) this.closeViewsForPlace();
  }

  /** A text that a view names: the views close over it, so that it is what she sees. */
  protected async openViewPart(id: string): Promise<void> {
    await this.store.openBranch(id);
    if (this.session.current()?.id === id) this.closeViewsForPlace();
  }

  /** A part chosen on the calendar opens in the editor. */
  protected async openCalendarPart(id: string): Promise<void> {
    await this.store.openBranch(id);
    if (this.session.current()?.id === id) this.centre.uncover();
  }

  /** «Ver qué cambió»: the part, with what changed since it was approved, or its versions at its side. */
  protected async openCalendarChanges(id: string): Promise<void> {
    await this.openCalendarPart(id);
    if (this.session.current()?.id !== id) return;
    if (this.session.current()?.reopened) await this.approval.showChanges();
    else {
      this.panelComments.showVersions();
      this.workspace.showPanel(true);
    }
  }

  /** «Dar por aprobada» a part another model reads first: she is taken to it, where its card says how that goes. */
  protected async approveFromCalendar(id: string): Promise<void> {
    await this.openCalendarPart(id);
    if (this.session.current()?.id === id && !this.approval.busy()) await this.approval.approve();
  }

  private canPublishOrApprove(): boolean {
    const part = this.session.current();
    if (part?.publishable !== true) return false;
    return this.openWork.work()?.installments === true ? part.status !== 'published' : part.status === 'draft';
  }

  /** What the menu's item does: the publish dialog, or approving the text and then its cycle close, as the title bar's button. */
  private async publishOrApprove(): Promise<void> {
    if (this.openWork.work()?.installments === true) return this.openPublication(false);
    const id = this.session.current()?.id;
    await this.approval.approve();
    const now = this.session.current();
    if (now?.id === id && now?.status === 'approved') await this.openCycleClose();
  }

  /** A part, or a paragraph of it, chosen on Métricas opens in the editor. */
  protected async openMetricsPart(target: PartTarget): Promise<void> {
    if (target.block === null) await this.store.openBranch(target.id);
    else await this.store.openBranchAt(target.id, target.block, target.sentence);
    if (this.session.current()?.id === target.id) this.centre.uncover();
  }

  /** «Ver en la Escaleta». */
  protected async openOutlineDocument(): Promise<void> {
    const outline = this.openWork.work()?.documents.find((document) => document.kind === 'outline');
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
      const work = this.openWork.work();
      if (work && passage.kind === 'document' && passage.quote !== null) this.documentViews.choose(modeKey(work.id, passage.id), 'text');
      await this.store.openBranchAtQuote(passage.id, passage.quote, byItself, missed);
      if (this.session.current()?.id === passage.id) this.closeViewsForPlace();
    }
    if (beside) afterNextRender(() => this.keepPanel(), { injector: this.injector });
  }

  private keepPanel(): void {
    this.workspace.showRootPanel(true);
    this.workspace.showPanel(true);
  }

  /** Where she is, for what she writes to the team. */
  private currentPlace(): OnScreen {
    const roots = this.roots;
    const current = this.session.current()?.id ?? null;
    return {
      page: this.authorPageShown(),
      view: this.viewUnderChat(),
      notebook: roots.notebookOpen(),
      root: roots.view()?.summary.id ?? null,
      newRoot: roots.draft() !== null || roots.templates() !== null,
      branch: current,
      document: this.openWork.work()?.documents.find((document) => document.id === current)?.kind ?? null,
    };
  }

  /** The chat is where she talks, not what she talks about: with it at the whole window, she is where she was. */
  private viewUnderChat(): CentreView | null {
    const view = this.centre.view();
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
  private shareScreen(): void {
    const place = (): OnScreen => this.currentPlace();
    this.bridge.place = place;
    inject(DestroyRef).onDestroy(() => { if (this.bridge.place === place) this.bridge.place = null; });
  }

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
    if (this.roots.view()?.summary.id !== id) return;
    this.closeViewsForPlace();
  }

  /** The publish dialog over the open part, or only its files with `outputsOnly`: what is typed waits while it is open. */
  private openPublication(outputsOnly: boolean): void {
    const workId = this.openWork.id();
    const branch = this.session.current();
    if (!workId || !branch?.publishable || this.publication()) return;
    this.listen.stop();
    this.session.holdForPublish();
    this.publication.set({ workId, branch, outputsOnly });
  }

  protected async openCycleClose(justPublished = false): Promise<void> {
    const target = this.closeTarget();
    if (!target) return;
    if (!justPublished && !await this.session.flushPending()) return;
    const current = this.closeTarget();
    if (!current || current.workId !== target.workId || current.branch.id !== target.branch.id) return;
    this.closeReady.set(false);
    this.centre.showClose({ ...current, justPublished });
  }

  private closeTarget(): { workId: string; branch: BranchView } | null {
    const workId = this.openWork.id();
    const branch = this.session.current();
    return workId && branch?.publishable && !this.cycleClose() ? { workId, branch } : null;
  }

  protected closePublish(): void {
    this.publication.set(null);
    this.session.releasePublish();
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
