import { ChangeDetectionStrategy, Component, computed, inject, output } from '@angular/core';
import { KiButton, KiEmptyState, KiIcon, KiList, KiListItem, KiTab, KiTabPanel, KiTabs } from '@kimen/angular';
import type { KiListChangeDetail, KiListCustomEvent, KiTabsCustomEvent } from '@kimen/elements/components';
import { es, fill } from '../../copy/es';
import { Chat } from '../chat';
import { MemoryPanel, TrayOffer } from '../memory';
import { ChatStore } from '../../state/chat.store';
import { ConnectionsStore } from '../../state/connections.store';
import { CommentsStore } from '../../state/comments.store';
import { NOW, nowWhen, versionsOf } from '../../rules/versions';
import { DraftStore } from '../../state/draft.store';
import { NormStore } from '../../state/norm.store';
import { WorkStore } from '../../state/work.store';
import { CheckPanel } from './check-panel';
import { CommentPanel } from './comment-panel';
import { PreparePanel } from './prepare-panel';

/** The side panel shows the norm check, chat, branch comments or version history. */
@Component({
  selector: 'vv-panel',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiEmptyState, KiIcon, KiList, KiListItem, KiTab, KiTabPanel, KiTabs, CheckPanel, CommentPanel, PreparePanel, Chat, MemoryPanel, TrayOffer],
  templateUrl: './panel.html',
  styleUrl: './panel.css',
})
export class Panel {
  private readonly store = inject(WorkStore);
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
    if (tab === 'preparar') return tab;
    return 'chat';
  });
  protected readonly showChat = computed(() => this.tab() === 'chat' && this.chat.available() && !this.norm.open());
  protected readonly copy = es.panel;
  protected readonly versions = es.versions;
  protected readonly prepare = es.prepare;
  protected readonly normHeading = es.norm.heading;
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

  protected chosenTab(event: KiTabsCustomEvent<{ value: string }>): void {
    const tab = event.detail.value;
    if (tab !== 'chat' && tab !== 'comentarios' && tab !== 'versiones' && tab !== 'preparar') return;
    if (this.store.editorBusy()) return;
    if (tab !== 'versiones') this.store.backToNow();
    this.comments.tab.set(tab);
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

  readonly publish = output<void>();
}
