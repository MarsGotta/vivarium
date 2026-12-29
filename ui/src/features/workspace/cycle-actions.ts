import { ChangeDetectionStrategy, Component, DestroyRef, ElementRef, computed, inject, input, output, signal, viewChild } from '@angular/core';
import { KiButton, KiDivider, KiIcon, KiIconButton, KiMenu, KiMenuItem } from '@kimen/angular';
import { bookCopy } from '../../copy/book';
import { agree, es, fill } from '../../copy/es';
import { ApprovalStore } from '../../state/approval.store';
import { BookRequest } from '../../state/book.store';
import { lowerFirst } from '../../rules/phrases';
import type { BranchView } from '../../engine/bindings';
import { carriesCover } from '../../rules/cover';
import { copyNotice } from '../../rules/phrases';
import { BranchDialogs } from '../../state/branch-dialogs';
import { ChatStore } from '../../state/chat.store';
import { DraftStore } from '../../state/draft.store';
import { ListenStore } from '../../state/listen.store';
import { NormStore } from '../../state/norm.store';
import { CommentsStore } from '../../state/comments.store';
import { ConnectionsStore } from '../../state/connections.store';
import { CoverStore } from '../../state/cover.store';
import { ReadingStore } from '../../state/reading.store';
import { SecondReadingStore } from '../../state/second-reading.store';
import { ShellActions } from '../../state/shell-actions';
import { WorkStore } from '../../state/work.store';
import { documentOf } from './navigator-places';
import { Toast } from './toast';
import { ActionButton, type ActionOutcome } from '../../shared/action-button';

interface Notice {
  readonly text: string;
  readonly copied: boolean;
}

/** An entry of the «⋯» of a part, or the line between its two groups. */
interface MoreItem {
  readonly value: string;
  readonly label: string;
  readonly shortcut: string | undefined;
}

const NOTICE_MS = 5000;

/** The title-bar cycle actions and the notice shown after copying a branch for publication. */
@Component({
  selector: 'vv-cycle-actions',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDivider, KiIcon, KiIconButton, KiMenu, KiMenuItem, Toast, ActionButton],
  templateUrl: './cycle-actions.html',
  styleUrl: './cycle-actions.css',
  host: {
    '(document:keydown.meta.shift.c)': 'shortcut($event)',
    '(document:keydown)': 'shortcuts($event)',
  },
})
export class CycleActions {
  private readonly root = inject<ElementRef<HTMLElement>>(ElementRef);
  protected readonly store = inject(WorkStore);
  private readonly comments = inject(CommentsStore);
  private readonly listen = inject(ListenStore);
  protected readonly norm = inject(NormStore);
  protected readonly drafts = inject(DraftStore);
  protected readonly draftsCopy = es.drafts;
  protected readonly chat = inject(ChatStore);
  private readonly reading = inject(ReadingStore);
  private readonly second = inject(SecondReadingStore);
  private readonly connections = inject(ConnectionsStore);
  protected readonly reviewCopy = es.review;
  private readonly shell = inject(ShellActions);
  private readonly dialogs = inject(BranchDialogs);
  private readonly covers = inject(CoverStore);
  private readonly approval = inject(ApprovalStore);
  private readonly publishing = inject(BookRequest);
  private readonly menu = viewChild<string, ElementRef<HTMLKiMenuElement>>('menu', { read: ElementRef });
  private noticeTimer: ReturnType<typeof setTimeout> | undefined;
  private copying = false;

  readonly cycleClose = output<void>();
  /** Whether the actions of a part belong to what is open: a view, a root or the notebook has none. */
  readonly active = input(true);
  readonly returnToEditor = output<void>();
  protected readonly closeCopy = es.cycleClose;

  readonly publish = output<void>();

  protected readonly copy = es.cycle;
  protected readonly normCopy = es.norm;
  /** The open branch when it is one that can be published: only then does the "…" menu have something to offer. */
  protected readonly branch = computed(() => {
    const view = this.store.current();
    return view?.publishable ? view : null;
  });
  /** Whether the open branch is a chapter or an episode, which has the «⋯» only for its header image. */
  protected readonly holder = computed(() => this.branch() === null && carriesCover(this.store.current()));
  /** Whether the work comes out together: its texts are approved, and publishing is one step for all of it. */
  private readonly together = computed(() => this.store.work()?.installments === false);
  /** Whether "Marcar como publicada" is shown: a publishable branch of a work in installments that is not published. */
  protected readonly showMarkPublished = computed(() => {
    const view = this.branch();
    return view !== null && view.status !== 'published' && !this.together();
  });
  /** «Aprobar el tema», in the bar of a draft of a work that comes out together. */
  protected readonly approveName = computed(() => {
    const view = this.branch();
    if (!view || !this.together() || view.status !== 'draft') return null;
    return fill(bookCopy.approve, { article: lowerFirst(agree(es.outside.article, view.level.gender)), noun: view.level.noun });
  });
  /** Whether the open branch is one of the work's documents (Semilla, Tono, Escaleta, Dónde estamos): they have no actions of a part. */
  private readonly isDocument = computed(() => {
    const id = this.store.current()?.id;
    return id !== undefined && (this.store.work()?.documents ?? []).some((document) => document.id === id);
  });
  /** Whether the group of actions is drawn: a branch is open and it is not a document of the work or an episode's notes. */
  readonly shown = computed(() => this.active() && this.store.current() !== null && !this.isDocument() && !this.store.isNote());
  /** Whether the open part is published: it offers to copy it for publishing and nothing else of the cycle. */
  protected readonly published = computed(() => this.branch() !== null && this.store.current()?.status === 'published');
  /** The group's name, as BarraTitulo.dc.html draws it, with the open branch's own level. */
  protected readonly groupLabel = computed(() => {
    const view = this.store.current();
    return view ? this.groupName(view) : null;
  });
  /** The work's Escaleta, which the «⋯» opens (MenusEscribir: «Ver la Escaleta»), when the work has one. */
  private readonly outline = computed(() => documentOf(this.store, 'outline'));
  /**
   * The «⋯» of a part (MenusEscribir, «Más acciones del ciclo»): actions only, never a destination (R74 of the design
   * review), starting with what changes the part's state. A published part leaves out the copy, which its bar
   * already offers.
   */
  protected readonly moreItems = computed<readonly MoreItem[]>(() => {
    const items: MoreItem[] = [];
    const add = (value: string, label: string, shortcut?: string): void => void items.push({ value, label, shortcut });
    // A chapter or an episode has no cycle of its own: its «⋯» offers only its header image.
    if (!this.branch()) return this.holderItems();
    const state = this.stateLabel();
    if (state) add('state', state);
    add('close', this.closeCopy.action);
    add('book', bookCopy.menu);
    if (this.canName()) add('named', this.copy.named, this.copy.namedShortcut);
    if (!this.published()) add('copy', this.copy.copy, this.copy.shortcut);
    const cover = this.coverLabel();
    if (cover) add('cover', cover);
    return [...items, ...this.placeItems()];
  });

  /** What the «⋯» of a chapter or an episode offers: its header image. */
  private holderItems(): MoreItem[] {
    const label = this.coverLabel();
    return label ? [{ value: 'cover', label, shortcut: undefined }] : [];
  }

  /** The last group of the «⋯»: where the part's versions and the work's Escaleta are, after a divider. */
  private placeItems(): MoreItem[] {
    const [versions, outline] = [this.store.keepsVersions(), this.outline() !== null];
    return [
      { value: 'divider', label: '', shortcut: undefined },
      ...(versions ? [{ value: 'versions', label: this.copy.versions, shortcut: undefined }] : []),
      ...(outline ? [{ value: 'outline', label: this.copy.outline, shortcut: undefined }] : []),
      { value: 'addMaterial', label: es.navigator.addMaterial, shortcut: undefined },
      { value: 'treeSettings', label: es.treeSettings.menu, shortcut: undefined },
    ];
  }

  /** What «⋯» offers for the part's header image: to add one or to change it; nothing while a version is read. */
  private readonly coverLabel = computed(() => {
    if (!this.covers.takes()) return null;
    return this.store.cover() ? es.cover.menuChange : es.cover.menuAdd;
  });
  protected readonly notice = signal<Notice | null>(null);
  /** With no AI connected, «Borrador» waits for one and says how to connect it (E05), as the row's menu does. */
  protected readonly noAi = computed(() => (this.connections.connected() ? null : es.branchMenu.needsAi));

  /** What «⋯» offers for the part's state, in full words: «Aprobar» a draft, or without waiting for its reading, and the day of an approved part. */
  protected readonly stateLabel = computed(() => {
    if (!this.shell.can('state')) return null;
    const status = this.store.current()?.status;
    const control = es.control;
    if (status === 'draft') return this.approveLabel();
    // A day of delivery is a thing of installments.
    if (this.together()) return null;
    return status === 'approved' ? control.schedule : status === 'scheduled' ? control.scheduled : null;
  });

  private approveLabel(): string {
    return this.second.active()?.trigger === 'approve' ? es.secondReading.approveWithout : es.control.approve;
  }

  /** Whether a named version can be saved of the open branch: it has a place for versions and it is not a version being read. */
  protected readonly canName = computed(() => this.branch() !== null && this.store.keepsVersions() && !this.store.reading());

  constructor() {
    const destroy = inject(DestroyRef);
    destroy.onDestroy(() => clearTimeout(this.noticeTimer));
    const owned = [
      this.shell.register('review', () => this.review(), () => this.store.current() !== null),
      this.shell.register('draft', () => this.requestDraft(), () => this.groupLabel() !== null && this.drafts.canRequest()),
    ];
    destroy.onDestroy(() => owned.forEach((release) => release()));
  }

  /** «Guardar versión con nombre…»: asks for the name, then records the branch as it is saved. */
  protected openNamed(): void {
    this.closeMenu();
    this.dialogs.show({ kind: 'named' });
  }

  /** ⌥⌘S and ⇧⌘C, the two that «⋯» shows and the macOS menu has not. */
  protected shortcuts(event: KeyboardEvent): void {
    const run = this.shortcutFor(event);
    if (!run || this.root.nativeElement.closest('[inert]')) return;
    event.preventDefault();
    run();
  }

  private shortcutFor(event: KeyboardEvent): (() => void) | null {
    const held = [[event.metaKey, '⌘'], [event.ctrlKey, '⌃'], [event.altKey, '⌥'], [event.shiftKey, '⇧']] as const;
    const chord = held.map(([down, sign]) => (down ? sign : '')).join('') + event.code;
    if (event.repeat || event.isComposing) return null;
    if (chord === '⌘⌥KeyS') return this.canName() ? () => this.openNamed() : null;
    if (chord === '⌘⇧KeyC') return this.branch() !== null ? () => void this.choose() : null;
    return null;
  }

  private groupName(branch: BranchView): string {
    return fill(this.copy.toolbar, { of: `${agree(this.copy.of, branch.level.gender)} ${branch.level.noun}` });
  }

  /** «Revisar»: the text comes back to view and its panel opens beside it; pressed again while it is open, it reads the text anew. */
  protected review(): void {
    this.closeMenu();
    this.returnToEditor.emit();
    this.listen.stop();
    this.store.panelShown.set(true);
    void this.norm.show();
  }

  /** "Borrador": the request is asked in the editor, so the screen the author is on gives way first. */
  protected requestDraft(): void {
    this.returnToEditor.emit();
    this.drafts.openRequest();
  }

  /** Approves the text, and opens the cycle close once it is approved. */
  protected async approve(): Promise<void> {
    this.closeMenu();
    const id = this.store.current()?.id;
    await this.approval.approve();
    const now = this.store.current();
    if (now?.id === id && now?.status === 'approved') this.cycleClose.emit();
  }

  /** "Marcar como publicada": opens the publish dialog. */
  protected markPublished(): void {
    this.closeMenu();
    this.publish.emit();
  }

  protected openClose(): void {
    this.closeMenu();
    this.cycleClose.emit();
  }

  /** What the "…" menu chose. */
  protected selected(event: Event): void {
    const { value } = (event as CustomEvent<{ value: string }>).detail;
    const act: Record<string, () => void> = {
      state: () => this.shell.run('state'),
      close: () => this.openClose(),
      book: () => this.publishing.workId.set(this.store.work()?.id ?? null),
      named: () => this.openNamed(),
      copy: () => void this.choose(),
      cover: () => this.openCover(),
      versions: () => this.comments.tab.set('versiones'),
      outline: () => this.openOutline(),
      addMaterial: () => this.shell.run('addMaterial'),
      treeSettings: () => this.shell.run('treeSettings'),
    };
    act[value]?.();
  }

  /** The box where the header image is put: the text comes back to view first. */
  private openCover(): void {
    this.returnToEditor.emit();
    this.covers.openBox();
  }

  private openOutline(): void {
    const outline = this.outline();
    if (outline) void this.store.openBranch(outline.id);
  }

  protected closeMenu(): void {
    const menu = this.menu()?.nativeElement;
    if (menu) menu.open = false;
  }

  protected shortcut(event: Event): void {
    if (!(event instanceof KeyboardEvent) || !this.branch() || event.repeat || event.isComposing) return;
    if (this.root.nativeElement.closest('[inert]')) return;
    event.preventDefault();
    void this.choose();
  }

  /** The button of the bar: how it went is told by the button, and the rest in the notice under it. */
  protected readonly copyPart = async (): Promise<ActionOutcome> => {
    await this.choose();
    const said = this.notice();
    return said && !said.copied ? said.text : null;
  };

  protected async choose(): Promise<void> {
    this.closeMenu();
    const workId = this.store.work()?.id;
    const branch = this.branch();
    if (!workId || !branch || this.copying) return;
    this.copying = true;
    clearTimeout(this.noticeTimer);
    this.notice.set(null);
    const result = await this.store.copyForPublishing(workId, branch.id);
    this.copying = false;
    const copied = typeof result !== 'string';
    // The header image is no part of the copied text: it is uploaded by hand where she publishes.
    this.notice.set({ text: copyNotice(branch, result, this.store.cover() !== null), copied });
    this.noticeTimer = setTimeout(() => this.notice.set(null), NOTICE_MS);
  }

}
