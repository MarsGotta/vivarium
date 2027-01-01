import { ChangeDetectionStrategy, Component, DestroyRef, computed, inject, resource, signal } from '@angular/core';
import { KiButton, KiStatus } from '@kimen/angular';
import { es } from '../../copy/es';
import { EngineError } from '../../engine/error';
import { Engine } from '../../engine/engine.service';
import { menuWord } from '../../rules/cloud/cloud';
import { listenTo } from '../../rules/listen-to';
import { SpaceStore } from '../../state/library/space.store';

/** The «Espacio de autoría» panel of AjustesSecciones.dc.html: where the space is, and a way to open another. */
@Component({
  selector: 'vv-space-settings',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiStatus],
  templateUrl: './space-settings.html',
  styleUrl: './panel.css',
})
export class SpaceSettings {
  private readonly engine = inject(Engine);
  private readonly space = inject(SpaceStore);
  private readonly changed = signal(0);
  protected readonly copy = es.settings;
  /** What is said of each way a change of space can end. */
  private readonly became = { changed: null, notASpace: this.copy.notASpace, unsaved: this.copy.spaceUnsaved, failed: this.copy.spaceFailed };
  protected readonly folder = resource({
    params: () => this.changed(),
    loader: () => this.engine.spaceFolder(),
  });
  protected readonly keeps = resource({
    params: () => this.changed(),
    loader: () => this.engine.keepsVersions(),
  });
  protected readonly notice = signal<string | null>(null);
  protected readonly changing = signal(false);
  protected readonly cloudName = es.cloud.title;
  protected readonly cloudOpen = es.cloud.change_.open;
  protected readonly cloudState = resource({
    params: () => this.changed(),
    loader: () => this.engine.cloudStatus(),
  });
  protected readonly cloudWord = computed(() => (this.cloudState.hasValue() ? menuWord(this.cloudState.value()) : ''));

  constructor() {
    const destroy = inject(DestroyRef);
    void listenTo(destroy, this.engine.onCloudChanged, () => this.cloudState.reload());
    void listenTo(destroy, this.engine.onSpaceChanged, () => this.changed.update((count) => count + 1));
  }

  /** The page of the copy stands in the main window: it is asked to show it. */
  protected openCloud(): void {
    void this.engine.openCloudPage().catch(() => this.notice.set(this.copy.spaceFailed));
  }

  /** The folders of the space's path, which give way to an ellipsis when the line is short. */
  protected head(path: string): string {
    return path.slice(0, path.lastIndexOf('/') + 1);
  }

  /** The space's own folder, always shown whole. */
  protected tail(path: string): string {
    return path.slice(path.lastIndexOf('/') + 1);
  }

  /** Shows the space's folder in the Finder: the engine resolves it, so no path is built here. */
  protected async reveal(): Promise<void> {
    this.notice.set(null);
    try {
      await this.engine.revealInFinder({ kind: 'space' });
    } catch (error) {
      this.notice.set(error instanceof EngineError && error.code === 'notFound' ? this.copy.revealMissing : this.copy.revealFailed);
    }
  }

  /**
   * Opens another folder the way the first launch picks one: nothing is moved or created in either. The main window goes to it, once
   * what is open there is saved.
   */
  protected async choose(): Promise<void> {
    this.notice.set(null);
    this.changing.set(true);
    try {
      const folder = await this.space.pickFolder();
      if (folder) this.notice.set(this.became[await this.engine.askToChangeSpace(folder)]);
    } catch {
      this.notice.set(this.copy.spaceFailed);
    } finally {
      this.changing.set(false);
    }
  }
}
