import { NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, effect, inject, output, signal, untracked } from '@angular/core';
import { KiButton, KiIcon, KiIconButton, KiList, KiListItem } from '@kimen/angular';
import type { KiListChangeDetail, KiListCustomEvent } from '@kimen/elements/components';
import { es, fill } from '../../copy/es';
import { Chat } from '../chat';
import { MemoryPanel, TrayOffer } from '../memory';
import { OutsideList } from '../outside-files';
import { ChatStore } from '../../state/chat.store';
import { ConnectionsStore } from '../../state/connections.store';
import { CommentsStore } from '../../state/comments.store';
import { NOW, nowWhen, versionsOf } from '../../rules/versions';
import { DraftStore } from '../../state/draft.store';
import { MapPanel } from '../../state/map-panel';
import { NormStore } from '../../state/norm.store';
import type { OutsideRow } from '../../rules/outside-files';
import { OutsideStore } from '../../state/outside.store';
import { WorkStore } from '../../state/work.store';
import { CommentPanel } from './comment-panel';
import { ReviewPanel } from './review-panel';

/** The side panel shows «Revisar», chat, branch comments or version history. */
@Component({
  selector: 'vv-panel',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton, KiList, KiListItem, NgTemplateOutlet, CommentPanel, Chat, MemoryPanel, OutsideList, ReviewPanel, TrayOffer],
  templateUrl: './panel.html',
  styleUrl: './panel.css',
})
export class Panel {
  /** A text of the list of what changed outside, to open in the centre. */
  readonly openText = output<OutsideRow>();
  protected readonly outside = inject(OutsideStore);
  protected readonly store = inject(WorkStore);
  private readonly comments = inject(CommentsStore);
  protected readonly drafts = inject(DraftStore);
  protected readonly chat = inject(ChatStore);
  protected readonly connections = inject(ConnectionsStore);
  protected readonly loaded = this.store.loaded;
  protected readonly workId = computed(() => this.store.servedWork()?.id ?? null);
  protected readonly tab = computed(() => {
    const tab = this.comments.tab();
    if (tab === 'comentarios' && this.loaded()) return tab;
    if (tab === 'versiones' && this.keepsVersions()) return tab;
    return 'chat';
  });
  /** How many comments are open on the part: the count the tab draws beside its name, whatever the list is narrowed to. */
  protected readonly openComments = computed(() =>
    (this.store.commentCards() ?? []).filter(({ comment, ranges }) => comment.status === 'open' && ranges.length > 0).length);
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
  protected readonly keepsVersions = computed(() => this.store.keepsVersions() || this.drafts.versions().length > 0);
  protected readonly list = this.store.versions;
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
  protected readonly selected = this.store.selectedVersion;
  /** The list's name for a screen reader, with the kit's word for the kind of branch. */
  protected readonly listLabel = computed(() => {
    const level = this.store.current()?.level;
    return level ? versionsOf(level) : '';
  });

  /** The versions are those of one branch: another branch, or another work, gives the panel back to the chat. */
  private readonly branchId = computed(() => this.store.current()?.id);
  private readonly versionsLeft = effect(() => {
    this.branchId();
    untracked(() => {
      if (this.comments.tab() === 'versiones') this.comments.tab.set('chat');
    });
  });

  protected chooseTab(event: Event, tab: 'chat' | 'comentarios'): void {
    event.preventDefault();
    if (this.store.editorBusy()) return;
    this.store.backToNow();
    this.comments.tab.set(tab);
  }

  /** The versions give the panel back to the chat: the text goes back to what it is now. */
  protected closeVersions(): void {
    if (this.store.editorBusy()) return;
    this.store.backToNow();
    this.comments.tab.set('chat');
  }

  /** «Ver Borrados»: opens the group at the foot of the tree, which scrolls itself into view. */
  protected showDeleted(): void {
    this.store.deletedOpen.set(true);
  }

  protected chosen(event: KiListCustomEvent<KiListChangeDetail>): void {
    const id = event.detail.value;
    if (typeof id !== 'string') return;
    if (this.drafts.versions().some((version) => version.id === id)) {
      if (!this.drafts.busy() && !this.drafts.changing()) void this.drafts.restore(id);
    } else {
      this.store.chooseVersion(id);
    }
  }

}
