import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { KiAlert, KiButton, KiCheckbox, KiIcon, KiInput } from '@kimen/angular';
import { es } from '../../copy/es';
import type { FolderEntryKind, FolderPreview } from '../../engine/bindings';
import { EngineError } from '../../engine/client';
import { Engine } from '../../engine/engine.service';
import { ConnectionsStore } from '../../state/connections.store';
import { SpaceStore } from '../../state/space.store';

@Component({
  selector: 'vv-author-space',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiAlert, KiButton, KiCheckbox, KiIcon, KiInput],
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
  protected readonly versions = signal(false);
  protected readonly busy = signal(false);
  protected readonly error = signal('');
  protected readonly location = computed(() => {
    if (this.existing()) return this.preview()?.path ?? '';
    return [this.parent(), this.name().trim()].filter(Boolean).join('/');
  });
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
    this.versions.set(false);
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
        this.versions.set(false);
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
        versions: this.versions(),
      }));
    } catch (error) {
      this.error.set(error instanceof EngineError && error.code === 'folderTaken' ? this.copy.taken : this.copy.error);
    } finally {
      this.busy.set(false);
    }
  }
}
