import { ChangeDetectionStrategy, Component, computed, DestroyRef, inject, output, signal } from '@angular/core';
import { KiAlert, KiButton, KiCard, KiIcon } from '@kimen/angular';
import { StoppedList } from '../bring-in';
import { CloudArriving } from '../cloud';
import { es, fill } from '../../copy/es';
import type { TreeDraft } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { spaceComing } from '../../rules/cloud/cloud';
import { draftSaid } from '../../rules/library/library';
import { listenTo } from '../../rules/listen-to';
import { LibraryEmpty } from './empty';
import { LibraryTrees } from './trees';
import { VersionsCard } from './versions-card';
import { ConnectionsStore } from '../../state/team/connections.store';
import { CloudStore } from '../../state/cloud/cloud.store';
import { MigrationStore } from '../../state/bring-in/migration.store';
import { PracticeStore } from '../../state/voice/practice.store';
import { GuideButton } from './guide-button';
import { HeldForms } from '../../state/library/held-forms';
import { SpaceStore } from '../../state/library/space.store';
import { AuthorPages } from '../../state/shell/author-pages';
import { VoiceStore } from '../../state/voice/voice.store';
import { VisitStore } from '../../state/writing/visit.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';
import { AddTreeStore } from '../../state/bring-in/add-tree.store';
import { TreesStore } from '../../state/library/trees.store';
import { Copa } from '../../shared/copa';
import { AddTree } from './add-tree';
import { TreeRemoval } from './tree-removal';

/** The author space and its works, as the library draws them. */
@Component({
  selector: 'vv-library',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [AddTree, CloudArriving, Copa, KiAlert, KiButton, KiCard, KiIcon, StoppedList, GuideButton, LibraryEmpty, LibraryTrees, TreeRemoval, VersionsCard],
  templateUrl: './library.html',
  styleUrl: './library.css',
  host: { '(window:focus)': 'refresh(); practice.refreshGuide()' },
})
export class Library {
  protected readonly space = inject(SpaceStore);
  private readonly visit = inject(VisitStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly engine = inject(Engine);
  private readonly destroy = inject(DestroyRef);
  protected readonly voice = inject(VoiceStore);
  protected readonly cloudName = es.cloud.title;
  protected readonly pages = inject(AuthorPages);
  protected readonly copy = es.library;
  protected readonly connections = inject(ConnectionsStore);
  protected readonly migration = inject(MigrationStore);
  protected readonly trees = inject(TreesStore);
  private readonly forms = inject(HeldForms);
  protected readonly adding = inject(AddTreeStore);
  readonly newTree = output<string>();
  protected readonly locationError = signal<string | null>(null);
  protected readonly drafts = signal<TreeDraft[]>([]);
  protected readonly library = computed(() => {
    const status = this.space.status();
    return status?.kind === 'space' ? status : null;
  });
  protected readonly works = computed(() => this.library()?.works ?? []);
  private readonly cloud = inject(CloudStore);
  protected readonly bringing = es.cloud.bring.bringing;
  /** What is still to come of a space she went into while it was being brought. */
  protected readonly arriving = computed(() => {
    const progress = spaceComing(this.cloud.status());
    return progress?.trees?.some((tree) => tree.state !== 'here') ? progress : null;
  });
  protected readonly practice = inject(PracticeStore);


  constructor() {
    void this.voice.refresh();
    this.connections.refresh();
    void this.migration.refresh();
    void this.trees.load();
    this.refresh();
    void this.loadDraft();
    void this.practice.refreshGuide();
    // Ajustes › Conexiones asks for the Connections screen from its own window.
    void listenTo(this.destroy, this.engine.onOpenConnections, () => this.connections.open());
    const timer = setInterval(() => this.refresh(), 1500);
    this.destroy.onDestroy(() => clearInterval(timer));
  }

  /** «Voz actual y voz ideal · una propuesta del último cierre»: what the voice button holds when there is something to decide. */
  protected readonly voiceNote = computed(() => {
    const count = this.voice.pending().length;
    return count === 1 ? this.copy.voicePending.one : fill(this.copy.voicePending.many, { n: String(count) });
  });

  /** The same in words under the title, with the way to them: «Tu voz tiene una propuesta del último cierre.» */
  protected readonly voiceCue = computed(() => {
    const count = this.voice.pending().length;
    return count === 1 ? this.copy.voiceCue.one : fill(this.copy.voiceCue.many, { n: String(count) });
  });
  protected readonly voiceCueOpen = computed(() => (this.voice.pending().length === 1 ? this.copy.voiceCueOpen.one : this.copy.voiceCueOpen.many));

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
      await this.trees.discardDraft(id);
      this.forms.drop(`tree/${id}`);
      this.drafts.update((drafts) => drafts.filter((draft) => draft.id !== id));
    } catch {
      // Keep the draft visible when its removal could not be saved.
    }
  }

  protected async locate(id: string): Promise<void> {
    this.locationError.set(null);
    try {
      const folder = await this.space.pickFolder();
      if (!folder) return;
      await this.trees.locate(id, folder);
      this.refresh();
    } catch {
      this.locationError.set(id);
    }
  }

  protected async forget(id: string): Promise<void> {
    await this.trees.forget(id);
    this.refresh();
  }

  protected open(id: string): void {
    // The library says that it did not open.
    this.visit.openWork(id).catch(() => undefined);
  }

  /** «No se ha podido abrir «Mareas».»: the tree she asked for is still closed. */
  protected readonly openFailed = computed(() => {
    const work = this.works().find((one) => one.id === this.openWork.openFailed());
    return work ? fill(this.copy.openFailed, { title: work.title }) : null;
  });

  protected openSettings(): void {
    void this.engine.openSettings();
  }

  protected readonly leftHalf = (draft: TreeDraft): string => draftSaid(draft, Date.now() / 1000);

  protected draftSummary(draft: TreeDraft): string {
    const seed = draft.zeed.premise.trim() ? this.copy.draftSeed.withPremise : this.copy.draftSeed.blank;
    const count = draft.roots.length;
    const roots = (count === 1 ? this.copy.draftRoots.one : this.copy.draftRoots.many).replace('{count}', String(count));
    return `${seed} · ${roots}`;
  }
}
