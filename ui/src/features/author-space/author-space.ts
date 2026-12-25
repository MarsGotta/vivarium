import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { KiAlert, KiButton, KiCheckbox, KiIcon, KiInput } from '@kimen/angular';
import { es } from '../../copy/es';
import type { FolderEntryKind, FolderPreview } from '../../engine/bindings';
import { EngineError } from '../../engine/client';
import { Engine } from '../../engine/engine.service';
import { ConnectionsStore } from '../../state/connections.store';
import { SpaceStore } from '../../state/space.store';
import { Waits } from '../../shared/waits';

@Component({
  selector: 'vv-author-space',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiAlert, KiButton, KiCheckbox, KiIcon, KiInput, Waits],
  templateUrl: './author-space.html',
  styleUrls: ['../../styles/wizard.css', './author-space.css'],
})
export class AuthorSpace {
  private readonly engine = inject(Engine);
  private readonly space = inject(SpaceStore);
  protected readonly connections = inject(ConnectionsStore);
  protected readonly copy = es.authorSpace;
  protected readonly existing = signal(false);
  protected readonly name = signal('');
  protected readonly parent = signal('');
  protected readonly preview = signal<FolderPreview | null>(null);
  protected readonly versions = signal(true);
  protected readonly busy = signal(false);
  protected readonly error = signal('');
  protected readonly location = computed(() => {
    if (this.existing()) return home(this.preview()?.path ?? '');
    return home([this.parent(), this.name().trim()].filter(Boolean).join('/'));
  });
  /** The folder's entries as the drawing lists them: the folders that are not trees share one row. */
  protected readonly rows = computed(() => {
    const entries = this.preview()?.entries ?? [];
    const folders = entries.filter((entry) => entry.kind === 'folder');
    const rows = entries.filter((entry) => entry.kind !== 'folder').map((entry) => ({ name: entry.name, kind: entry.kind }));
    if (folders.length > 0) rows.splice(Math.min(1, rows.length), 0, { name: folders.map((entry) => entry.name).join(' · '), kind: 'folder' as FolderEntryKind });
    return rows;
  });
  /** Whether to start saving versions: what the box says, unless the folder already keeps them. */
  private readonly startsVersions = computed(() => this.versions() && !(this.existing() && this.preview()?.keepsVersions));
  protected readonly valid = computed(() => this.existing() ? !!this.preview() : !!this.parent() && !!this.name().trim());
  protected readonly icons: Record<FolderEntryKind, string> = {
    work: 'book-open', manuscript: 'book-open', folder: 'folder-open', guide: 'feather', file: 'file-text',
  };

  constructor() {
    void this.engine.defaultAuthorFolder().then((path) => {
      if (path && !this.parent()) this.parent.set(path);
    }).catch(() => undefined);
  }

  protected select(existing: boolean): void {
    if (this.existing() === existing) return;
    this.existing.set(existing);
    this.versions.set(true);
    this.error.set('');
  }

  protected async pick(): Promise<void> {
    this.busy.set(true);
    this.error.set('');
    try {
      const folder = await this.engine.pickAuthorFolder();
      if (!folder) return;
      if (this.existing()) {
        this.preview.set(await this.engine.previewSpace(folder));
        this.versions.set(true);
      } else {
        this.parent.set(folder);
      }
    } catch {
      this.error.set(this.copy.error);
    } finally {
      this.busy.set(false);
    }
  }

  protected async open(): Promise<void> {
    const target = this.existing() ? this.preview()?.path : this.parent();
    if (!target || !this.valid() || this.busy()) return;
    this.busy.set(true);
    this.error.set('');
    try {
      this.space.apply(await this.engine.chooseSpace({
        folder: target,
        name: this.existing() ? null : this.name().trim(),
        versions: this.startsVersions(),
      }));
    } catch (error) {
      this.error.set(error instanceof EngineError && error.code === 'folderTaken' ? this.copy.taken : this.copy.error);
    } finally {
      this.busy.set(false);
    }
  }
}

/** Shows the author's home folder as `~`, as the drawing does. */
function home(path: string): string {
  return path.replace(/^\/Users\/[^/]+(?=\/|$)/, '~');
}
