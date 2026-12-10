import { ChangeDetectionStrategy, Component, computed, inject, output, signal } from '@angular/core';
import { KiIcon, KiList, KiListItem, KiTab, KiTabPanel, KiTabs } from '@kimen/angular';
import type { KiListChangeDetail, KiListCustomEvent, KiTabsCustomEvent } from '@kimen/elements/components';
import { es } from '../../copy/es';
import { versionsOf } from '../../rules/versions';
import { NormStore } from '../../state/norm.store';
import { WorkStore } from '../../state/work.store';
import { CheckPanel } from './check-panel';

/** A tab of the panel that works: the chat, or the versions of the open branch. */
type Tab = 'chat' | 'versiones';

/**
 * The side panel: the norm check when it is open; otherwise the chat, which needs an AI, and beside
 * it, in a space that keeps versions, the Versions tab, which lists the versions of the open branch
 * and lets the author read one. The comments come with their change, exactly as drawn.
 */
@Component({
  selector: 'vv-panel',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiList, KiListItem, KiTab, KiTabPanel, KiTabs, CheckPanel],
  templateUrl: './panel.html',
  styleUrl: './panel.css',
})
export class Panel {
  private readonly store = inject(WorkStore);
  /** The tab the panel shows: the chat, as SinIA draws it, until the author chooses the versions. */
  protected readonly tab = signal<Tab>('chat');
  protected readonly copy = es.panel;
  protected readonly versions = es.versions;
  protected readonly normHeading = es.norm.heading;
  protected readonly norm = inject(NormStore);
  /** Whether the author space keeps versions: the tab that lists them is shown then, and only then. */
  protected readonly keepsVersions = this.store.keepsVersions;
  /** Whether the panel shows the versions of the open branch rather than the chat. */
  protected readonly onVersions = computed(() => this.tab() === 'versiones' && this.store.keepsVersions());
  protected readonly list = this.store.versions;
  protected readonly selected = this.store.selectedVersion;
  /** The list's name for a screen reader, with the kit's word for the kind of branch. */
  protected readonly listLabel = computed(() => {
    const level = this.store.current()?.level;
    return level ? versionsOf(level) : '';
  });

  protected chosenTab(event: KiTabsCustomEvent<{ value: string }>): void {
    this.tab.set(event.detail.value === 'versiones' ? 'versiones' : 'chat');
  }

  protected chosen(event: KiListCustomEvent<KiListChangeDetail>): void {
    const id = event.detail.value;
    if (typeof id === 'string') this.store.chooseVersion(id);
  }

  readonly publish = output<void>();
}
