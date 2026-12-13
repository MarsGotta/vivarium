import { ChangeDetectionStrategy, Component, DestroyRef, computed, effect, inject, signal, untracked } from '@angular/core';
import { KiIcon, KiIconButton, KiKbd } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { BranchView, PlaceKind, ReviewStage } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { BranchDialogs } from '../../state/branch-dialogs';
import { LayoutStore } from '../../state/layout.store';
import { SpaceStore } from '../../state/space.store';
import { EditorBridge } from '../../state/editor-bridge';
import { MetricsStore } from '../../state/metrics.store';
import { ShellActions } from '../../state/shell-actions';
import { DraftStore } from '../../state/draft.store';
import { matchesShortcut } from '../../rules/dictation';
import { type Place, type ViewName, samePlace } from '../../rules/history';
import { ScreenHistory } from '../../state/screen-history';
import { DictationStore } from '../../state/dictation.store';
import { ListenStore } from '../../state/listen.store';
import { ReviewStore } from '../../state/review.store';
import { WorkStore } from '../../state/work.store';
import { WorkMap } from '../maps';
import { WorkCalendar } from '../calendar';
import { WorkTimeline } from '../timeline';
import { WorkCanon } from '../canon';
import { MetricsPane } from '../metrics';
import { NotebookPane } from '../notebook';
import { RootDialogs, RootNameDialog, RootPane } from '../roots';
import { ColumnHandle } from './column-handle';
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

/** The workspace of an open work, as SinIA draws it: title bar, navigator, editor, panel and status bar. */
@Component({
  selector: 'vv-workspace',
  changeDetection: ChangeDetectionStrategy.OnPush,
  providers: [ListenStore, MetricsStore, DraftStore, ScreenHistory],
  imports: [BranchDialog, ColumnHandle, KiIcon, KiIconButton, KiKbd, MetricsPane, Toast, TitleBar, Navigator, EditorPane, Panel, StatusBar, ConflictDialog, PublicationDialogs, NotebookPane, RootPane, RootNameDialog, RootDialogs, ReviewDialog, WorkMap, WorkTimeline, WorkCanon, WorkCalendar, CycleCloseScreen, DraftDialog, DictationPill],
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
  protected readonly branchDialogs = inject(BranchDialogs);
  private readonly engine = inject(Engine);
  private readonly bridge = inject(EditorBridge);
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
  protected readonly review = inject(ReviewStore);
  protected readonly mapOpen = signal(false);
  protected readonly mapScope = signal('');
  protected readonly timelineOpen = signal(false);
  protected readonly calendarOpen = signal(false);
  protected readonly timelineScope = signal('');
  protected readonly canonOpen = signal(false);
  /** The root card's «Abrir en el mapa» and the menus' «Ver en el mapa» open the map from wherever the author is. */
  private readonly rootPanelReset = effect(() => {
    if (!this.store.roots.active()) this.store.rootPanel.set(false);
  });
  private readonly mapRequested = effect(() => {
    if (this.store.mapRequest() && !untracked(this.mapOpen)) void this.toggleMap();
  });
  /** A root's «Canon» link, or any request for the lines a name speaks, opens the canon view. */
  private readonly canonRequested = effect(() => {
    if (this.store.canonRequest() !== null && !untracked(this.canonOpen)) void this.toggleCanon();
  });
  protected readonly title = computed(() => this.store.work()?.title ?? '');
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
      this.shell.register('focus', () => this.enterFocus(), () => when() && !this.focused() && this.store.current() !== null && !this.mapOpen() && !this.timelineOpen() && !this.canonOpen() && !this.calendarOpen() && this.metrics.view() === null),
      this.shell.register('map', () => void this.toggleMap(), when),
      this.shell.register('metrics', () => this.toggleMetrics(), when),
      this.shell.register('reveal', () => void this.revealBranch(), () => when() && this.store.current() !== null && !this.store.roots.active()),
      this.shell.register('navigator', () => this.navigatorShown.set(!this.navigatorShown()), () => !this.focused()),
      this.shell.register('panel', () => this.panelShown.set(!this.panelShown()), () => !this.focused()),
    ];
    inject(DestroyRef).onDestroy(() => owned.forEach((release) => release()));
  })();
  protected readonly crumb = computed(() => {
    if (this.mapOpen()) return this.mapCrumb();
    if (this.timelineOpen()) return this.timelineCrumb();
    if (this.canonOpen()) return es.canon.crumb;
    if (this.calendarOpen()) return es.calendar.heading;
    const metrics = this.metrics.view();
    if (metrics === 'roots') return es.metrics.title;
    if (metrics === 'craft') return [es.metrics.title, es.metrics.craft].join(es.titleBar.crumbSeparator);
    return this.writingCrumb();
  });

  protected readonly navigatorShown = this.store.navigatorShown;
  protected readonly panelShown = this.store.panelShown;

  protected readonly cycleClose = signal<{ workId: string; branch: BranchView; justPublished: boolean } | null>(null);
  protected readonly publication = signal<{ workId: string; branch: BranchView; outputsOnly: boolean } | null>(null);
  /** The window is covered by a question: the cycle close, the publish dialog or the outputs. */
  protected readonly covered = computed(() => (this.publication() || this.cycleClose() ? '' : null));
  /** A view of the work (map, timeline, calendar or metrics) stands in place of the writing row. */
  protected readonly viewOpen = computed(() => this.mapOpen() || this.timelineOpen() || this.canonOpen() || this.calendarOpen() || this.metrics.view() !== null);
  /** Where the author is now, as «Atrás» remembers it: a view, the notebook, a root or the branch in the editor. */
  private readonly openView = computed<ViewName | null>(() => {
    const flags: readonly [boolean, ViewName][] = [
      [this.mapOpen(), 'map'], [this.timelineOpen(), 'timeline'], [this.canonOpen(), 'canon'], [this.calendarOpen(), 'calendar'],
    ];
    const metrics = this.metrics.view();
    return flags.find(([open]) => open)?.[1] ?? (metrics ? (metrics === 'craft' ? 'metrics-craft' : 'metrics-roots') : null);
  });
  private readonly place = computed<Place | null>(() => {
    const view = this.openView();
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
      if (this.walking === 0 && this.last && now && !samePlace(this.last, now)) this.history.note(this.last);
      if (now) this.last = now;
    });
  });
  protected readonly calendarWork = computed(() => (this.calendarOpen() ? this.store.work()?.id ?? null : null));

  /** The place level of the trail: the open node's own label, and the whole way to it in its tooltip. */
  protected readonly crumbTitle = computed(() => {
    if (this.viewOpen() || this.store.roots.notebookOpen() || this.store.roots.view() || this.store.roots.draft()) return '';
    return this.writingTrail().filter(Boolean).join(es.titleBar.crumbSeparator);
  });

  private writingCrumb(): string {
    // The notebook is a place of its own: the trail must not keep the branch the author came from.
    if (this.store.roots.notebookOpen()) return es.notebook.name;
    const roots = this.store.roots;
    const trail = this.writingTrail().filter(Boolean);
    // A branch shows its own label: the levels above it are in the tooltip and in the navigator.
    if (!roots.view() && !roots.draft()) return trail.at(-1) ?? '';
    return trail.join(es.titleBar.crumbSeparator);
  }

  private writingTrail(): readonly (string | undefined)[] {
    const roots = this.store.roots;
    const view = roots.view();
    if (!view && !roots.draft()) return this.store.current()?.trail ?? [];
    return [es.roots.tab, roots.type()?.plural ?? view?.summary.typeId, view?.summary.name ?? es.roots.menu];
  }

  private timelineCrumb(): string {
    const scope = this.timelineScope();
    return scope ? fill(es.timeline.scopeTitle, { scope }) : es.timeline.generalTitle;
  }

  private mapCrumb(): string {
    const scope = this.mapScope();
    return scope ? fill(es.maps.scopeTitle, { scope }) : es.maps.generalTitle;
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

  /** ⌘[ goes back, as the button does; the dictation shortcut is read as before. */
  protected keydown(event: KeyboardEvent): void {
    if (event.metaKey && !event.shiftKey && !event.altKey && !event.ctrlKey && event.key === '[') {
      event.preventDefault();
      if (!event.repeat) void this.goBack();
      return;
    }
    this.dictationShortcut(event);
  }

  /** «Atrás»: the screen the author was on before this one; with none to go back to, one level up the trail. */
  protected async goBack(): Promise<void> {
    if (this.moving || this.publication()) return;
    if (this.cycleClose()) {
      this.cycleClose.set(null);
      return;
    }
    this.moving = true;
    this.walking += 1;
    try {
      const target = this.history.take(this.place());
      if (target) await this.restore(target);
      else if (this.place()?.kind === 'branch' || this.place() === null) this.close();
      else this.returnToEditor();
    } finally {
      this.moving = false;
      setTimeout(() => {
        this.walking -= 1;
        this.last = untracked(this.place) ?? this.last;
      }, 60);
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
    this.calendarOpen.set(false);
    this.metrics.view.set(null);
  }

  protected close(): void {
    void this.store.closeWork();
  }

  /** The cycle actions work on the open branch: a root, the map or the metrics give way to the editor first. */
  protected returnToEditor(): void {
    this.mapOpen.set(false);
    this.timelineOpen.set(false);
    this.canonOpen.set(false);
    this.calendarOpen.set(false);
    this.metrics.view.set(null);
    const current = this.store.current();
    if (this.store.roots.active() && current) void this.store.openBranch(current.id);
    else if (!current && this.store.resume()) this.store.follow();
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
      return;
    }
    if (!await this.store.flushPending()) return;
    this.listen.stop();
    this.metrics.view.set(null);
    this.mapOpen.set(false);
    this.timelineOpen.set(false);
    this.calendarOpen.set(false);
    this.canonOpen.set(true);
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
    this.calendarOpen.set(false);
    this.metrics.toggle();
  }

  /** A part, a document or a note of the notebook that the Settings window asked for opens over any view. */
  protected async openPlace(place: { kind: PlaceKind; id: string }): Promise<void> {
    if (place.kind === 'root') return this.openViewRoot(place.id);
    if (place.kind === 'entry') await this.store.openNotebook(place.id);
    else await this.store.openBranch(place.id);
    this.mapOpen.set(false);
    this.timelineOpen.set(false);
    this.canonOpen.set(false);
    this.calendarOpen.set(false);
    this.metrics.view.set(null);
  }

  protected async openViewRoot(id: string): Promise<void> {
    await this.store.openMentionRoot(id);
    if (this.store.roots.view()?.summary.id !== id) return;
    this.mapOpen.set(false);
    this.timelineOpen.set(false);
    this.canonOpen.set(false);
    this.calendarOpen.set(false);
    this.metrics.view.set(null);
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
