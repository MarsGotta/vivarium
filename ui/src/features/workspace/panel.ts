import { ChangeDetectionStrategy, Component, computed, inject, output } from '@angular/core';
import { KiIcon, KiList, KiListItem, KiTab, KiTabPanel, KiTabs } from '@kimen/angular';
import type { KiListChangeDetail, KiListCustomEvent, KiTabsCustomEvent } from '@kimen/elements/components';
import { es } from '../../copy/es';
import { Chat } from '../chat';
import { ChatStore } from '../../state/chat.store';
import { CommentsStore } from '../../state/comments.store';
import { versionsOf } from '../../rules/versions';
import { NormStore } from '../../state/norm.store';
import { WorkStore } from '../../state/work.store';
import { CheckPanel } from './check-panel';
import { CommentPanel } from './comment-panel';

/** The side panel shows the norm check, chat, branch comments or version history. */
@Component({
  selector: 'vv-panel',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiList, KiListItem, KiTab, KiTabPanel, KiTabs, CheckPanel, CommentPanel, Chat],
  templateUrl: './panel.html',
  styleUrl: './panel.css',
})
export class Panel {
  private readonly store = inject(WorkStore);
  private readonly comments = inject(CommentsStore);
  protected readonly chat = inject(ChatStore);
  protected readonly loaded = this.store.loaded;
  protected readonly tab = computed(() => {
    const tab = this.comments.tab();
    if (tab === 'comentarios' && this.loaded()) return tab;
    if (tab === 'versiones' && this.keepsVersions()) return tab;
    return 'chat';
  });
  protected readonly showChat = computed(() => this.tab() === 'chat' && this.chat.available() && !this.norm.open());
  protected readonly copy = es.panel;
  protected readonly versions = es.versions;
  protected readonly normHeading = es.norm.heading;
  protected readonly norm = inject(NormStore);
  /** Whether the author space keeps versions: the tab that lists them is shown then, and only then. */
  protected readonly keepsVersions = this.store.keepsVersions;
  protected readonly list = this.store.versions;
  protected readonly selected = this.store.selectedVersion;
  /** The list's name for a screen reader, with the kit's word for the kind of branch. */
  protected readonly listLabel = computed(() => {
    const level = this.store.current()?.level;
    return level ? versionsOf(level) : '';
  });

  protected chosenTab(event: KiTabsCustomEvent<{ value: string }>): void {
    const tab = event.detail.value;
    if (tab !== 'chat' && tab !== 'comentarios' && tab !== 'versiones') return;
    if (this.store.editorBusy()) return;
    if (tab !== 'versiones') this.store.backToNow();
    this.comments.tab.set(tab);
  }

  protected chosen(event: KiListCustomEvent<KiListChangeDetail>): void {
    const id = event.detail.value;
    if (typeof id === 'string') this.store.chooseVersion(id);
  }

  readonly publish = output<void>();
}
