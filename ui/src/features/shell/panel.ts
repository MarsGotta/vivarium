import { NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, effect, inject, output, signal, untracked } from '@angular/core';
import { KiButton, KiIcon, KiIconButton, KiList, KiListItem } from '@kimen/angular';
import type { KiListChangeDetail, KiListCustomEvent } from '@kimen/elements/components';
import { es, fill } from '../../copy/es';
import { Chat, MemoryPanel, TrayOffer } from '../team';
import { OutsideList } from '../outside';
import { ChatStore } from '../../state/team/chat.store';
import { ConnectionsStore } from '../../state/team/connections.store';
import { CommentsStore } from '../../state/review/comments.store';
import { NOW, nowWhen, versionsOf } from '../../rules/writing/versions';
import { DraftStore } from '../../state/writing/draft.store';
import { MapPanel } from '../../state/shell/map-panel';
import { NormStore } from '../../state/language/norm.store';
import type { OutsideRow } from '../../rules/writing/outside-files';
import { OutsideStore } from '../../state/writing/outside.store';
import { VersionsStore } from '../../state/writing/versions.store';
import { WorkspaceStore } from '../../state/shell/workspace.store';
import { EditorSessionStore } from '../../state/writing/editor-session.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';
import { CommentPanel, ReviewPanel } from '../review';
import { OneStop } from '../../shared/one-stop';

/** The side panel shows «Revisar», chat, branch comments or version history. */
@Component({
  selector: 'vv-panel',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton, KiList, KiListItem, NgTemplateOutlet, CommentPanel, Chat, MemoryPanel, OutsideList, ReviewPanel, TrayOffer, OneStop],
  templateUrl: './panel.html',
  styleUrl: './panel.css',
})
export class Panel {
  /** A text of the list of what changed outside, to open in the centre. */
  readonly openText = output<OutsideRow>();
  protected readonly outside = inject(OutsideStore);
  protected readonly history = inject(VersionsStore);
  private readonly workspace = inject(WorkspaceStore);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly comments = inject(CommentsStore);
  protected readonly drafts = inject(DraftStore);
  protected readonly chat = inject(ChatStore);
  protected readonly connections = inject(ConnectionsStore);
  protected readonly loaded = this.session.loaded;
  protected readonly workId = computed(() => this.openWork.servedWork()?.id ?? null);
  protected readonly tab = computed(() => {
    const tab = this.comments.tab();
    if (tab === 'comentarios' && this.loaded()) return tab;
    if (tab === 'versiones' && this.keepsVersions()) return tab;
    return 'chat';
  });
  /** How many comments are open on the part: the count the tab draws beside its name, whatever the list is narrowed to. */
  protected readonly openComments = computed(() =>
    (this.comments.cards() ?? []).filter(({ comment, ranges }) => comment.status === 'open' && ranges.length > 0).length);
  /** The author chose to read the saved conversations with no AI connected. */
  protected readonly readingSaved = signal(false);
  /** The panel says «Escribes sin IA»: no AI is connected and the author has not asked for the saved conversations. */
  protected readonly withoutAi = computed(() => this.tab() === 'chat' && this.chat.noAi() && !this.readingSaved());
  protected readonly showChat = computed(() => this.tab() === 'chat' && this.chat.available() && !this.norm.open() && !this.withoutAi());
  protected readonly savedLabel = computed(() => {
    const count = this.chat.rows().length;
    return count === 1 ? this.copy.savedOne : fill(this.copy.saved, { count: String(count) });
  });
  protected readonly copy = es.panel;
  protected readonly versions = es.versions;
  protected readonly normHeading = es.review.action;
  /** What the map has chosen takes the panel for a while, as the check does. */
  protected readonly mapDetail = inject(MapPanel).detail;
  protected readonly norm = inject(NormStore);
  /** Whether the author space keeps versions: the tab that lists them is shown then, and only then. */
  protected readonly keepsVersions = computed(() => this.openWork.keepsVersions() || this.drafts.versions().length > 0);
  protected readonly list = this.history.listed;
  protected readonly rows = computed(() => {
    const list = this.list();
    const draft = this.drafts.versions();
    const current = list?.rows[0] ?? { id: NOW, primary: es.versions.now, secondary: '' };
    const now = list?.now ?? Math.floor(Date.now() / 1000);
    const rows = draft.map((edition, index) => {
      const when = nowWhen(Date.parse(edition.createdAt) / 1000, now);
      return {
        id: edition.id,
        primary: fill(es.drafts.history, { number: String(index + 1) }),
        secondary: edition.discarded ? `${when} · ${es.drafts.discardedRow}` : when,
      };
    }).reverse();
    return [
      { ...current, secondary: this.drafts.active() ? es.drafts.current : current.secondary },
      ...rows,
      ...(list?.rows.slice(1) ?? []),
    ];
  });
  protected readonly selected = this.history.selectedVersion;
  /** The list's name for a screen reader, with the kit's word for the kind of branch. */
  protected readonly listLabel = computed(() => {
    const level = this.session.current()?.level;
    return level ? versionsOf(level) : '';
  });

  private readonly branchId = computed(() => this.session.current()?.id);

  constructor() {
    effect(() => {
      this.branchId();
      untracked(() => this.comments.leaveVersions());
    });
  }

  protected chooseTab(event: Event, tab: 'chat' | 'comentarios'): void {
    event.preventDefault();
    if (this.session.editorBusy()) return;
    this.history.backToNow();
    this.comments.showTab(tab);
  }

  /** The versions give the panel back to the chat: the text goes back to what it is now. */
  protected closeVersions(): void {
    if (this.session.editorBusy()) return;
    this.history.backToNow();
    this.comments.showTab('chat');
  }

  /** «Ver Borrados»: opens the group at the foot of the tree, which scrolls itself into view. */
  protected showDeleted(): void {
    this.workspace.showDeleted(true);
  }

  protected chosen(event: KiListCustomEvent<KiListChangeDetail>): void {
    const id = event.detail.value;
    if (typeof id !== 'string') return;
    if (this.drafts.versions().some((version) => version.id === id)) {
      if (!this.drafts.busy() && !this.drafts.changing()) void this.drafts.restore(id);
    } else {
      this.history.chooseVersion(id);
    }
  }

}
