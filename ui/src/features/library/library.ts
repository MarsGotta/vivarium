import { ChangeDetectionStrategy, Component, computed, DestroyRef, inject, output, signal } from '@angular/core';
import { KiAlert, KiButton, KiCard, KiIcon, KiIconButton, KiTooltip } from '@kimen/angular';
import { StoppedList } from '../bring-in';
import { es } from '../../copy/es';
import type { TreeDraft } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { TreeCard } from './tree-card';
import { UpcomingDeliveries } from './upcoming';
import { VersionsCard } from './versions-card';
import { Yours } from './yours';
import { ConnectionsStore } from '../../state/connections.store';
import { MigrationStore } from '../../state/migration.store';
import { PracticeStore } from '../../state/practice.store';
import { GuideButton } from './guide-button';
import { SpaceStore } from '../../state/space.store';
import { VoiceStore } from '../../state/voice.store';
import { WorkStore } from '../../state/work.store';

/** The author space and its works, as the library draws them. */
@Component({
  selector: 'vv-library',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiAlert, KiButton, KiCard, KiIcon, KiIconButton, KiTooltip, StoppedList, GuideButton, TreeCard, UpcomingDeliveries, VersionsCard, Yours],
  templateUrl: './library.html',
  styleUrl: './library.css',
  host: { '(window:focus)': 'refresh(); practice.refreshGuide()' },
})
export class Library {
  protected readonly space = inject(SpaceStore);
  private readonly work = inject(WorkStore);
  private readonly engine = inject(Engine);
  private readonly destroy = inject(DestroyRef);
  protected readonly voice = inject(VoiceStore);
  protected readonly copy = es.library;
  protected readonly help = es.treeHelp;
  protected readonly connections = inject(ConnectionsStore);
  protected readonly migration = inject(MigrationStore);
  protected readonly connectionsCopy = es.connections;
  readonly newTree = output<string>();
  protected readonly locationError = signal<string | null>(null);
  protected readonly drafts = signal<TreeDraft[]>([]);
  protected readonly library = computed(() => {
    const status = this.space.status();
    return status?.kind === 'space' ? status : null;
  });
  protected readonly works = computed(() => this.library()?.works ?? []);
  protected readonly outside = computed(() => this.works().filter((work) => work.changedOutside));
  protected readonly practice = inject(PracticeStore);
  protected readonly offline = computed(() => !!this.connections.connection() && !this.connections.available());


  constructor() {
    void this.voice.refresh();
    this.connections.refresh();
    void this.migration.refresh();
    this.refresh();
    void this.loadDraft();
    void this.practice.refreshGuide();
    const timer = setInterval(() => this.refresh(), 1500);
    this.destroy.onDestroy(() => clearInterval(timer));
  }

  protected refresh(): void {
    void this.space.load();
  }

  private async loadDraft(): Promise<void> {
    try {
      const options = await this.engine.newTreeOptions();
      this.drafts.set(options.drafts);
    } catch {
      this.drafts.set([]);
    }
  }

  protected async discardDraft(id: string): Promise<void> {
    try {
      await this.engine.discardTreeDraft(id);
      this.drafts.update((drafts) => drafts.filter((draft) => draft.id !== id));
    } catch {
      // Keep the draft visible when its removal could not be saved.
    }
  }

  protected async locate(id: string): Promise<void> {
    this.locationError.set(null);
    try {
      const folder = await this.engine.pickAuthorFolder();
      if (!folder) return;
      await this.engine.locateMissingWork(id, folder);
      this.refresh();
    } catch {
      this.locationError.set(id);
    }
  }

  protected async forget(id: string): Promise<void> {
    await this.engine.forgetMissingWork(id);
    this.refresh();
  }

  protected open(id: string): void {
    void this.work.openWork(id);
  }

  protected openSettings(): void {
    void this.engine.openSettings();
  }

  protected draftSummary(draft: TreeDraft): string {
    const seed = draft.zeed.premise.trim() ? this.copy.draftSeed.withPremise : this.copy.draftSeed.blank;
    const count = draft.roots.length;
    const roots = (count === 1 ? this.copy.draftRoots.one : this.copy.draftRoots.many).replace('{count}', String(count));
    return `${seed} · ${roots}`;
  }

  protected outsideTitle(title: string): string {
    return this.copy.outside.replace('{title}', title);
  }
}
