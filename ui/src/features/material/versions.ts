import { ChangeDetectionStrategy, Component, computed, inject, input, output, resource, signal } from '@angular/core';
import { KiButton, KiIcon, KiList, KiListItem } from '@kimen/angular';
import { es } from '../../copy/es';
import { Engine } from '../../engine/engine.service';
import { NOW, versionName, versionRows } from '../../rules/writing/versions';
import { MaterialStore } from '../../state/material/material.store';
import { Waits } from '../../shared/waits';

/**
 * The versions of one canon document, as the Versions tab of a part gives them: «Ahora» and each version that changed the file,
 * newest first. Choosing one reads its exact text, and only «Recuperar esta versión» puts it back in that file and nowhere else.
 */
@Component({
  selector: 'vv-canon-versions',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiList, KiListItem, Waits],
  templateUrl: './versions.html',
  styleUrl: './versions.css',
})
export class CanonVersions {
  readonly workId = input.required<string>();
  readonly document = input.required<string>();
  readonly closed = output<void>();
  readonly restored = output<void>();
  private readonly engine = inject(Engine);
  private readonly material = inject(MaterialStore);
  protected readonly copy = es.versions;
  protected readonly canon = es.canon.versions;
  protected readonly chosen = signal<string>(NOW);
  protected readonly busy = signal(false);
  protected readonly failed = signal(false);
  private readonly now = Math.floor(Date.now() / 1000);
  protected readonly list = resource({
    params: () => ({ work: this.workId(), document: this.document() }),
    loader: ({ params }) => this.engine.canonVersions(params.work, params.document),
  });
  protected readonly rows = computed(() => (this.list.hasValue() ? versionRows(this.list.value().versions, this.list.value().modifiedAt, this.now) : []));
  protected readonly reading = computed(() => (this.chosen() === NOW ? null : this.chosen()));
  /** What the version being read holds, exactly. */
  protected readonly text = resource({
    params: () => {
      const id = this.reading();
      return id ? { work: this.workId(), document: this.document(), id } : undefined;
    },
    loader: ({ params }) => this.engine.canonVersionText(params.work, params.document, params.id),
  });
  protected readonly name = computed(() => {
    const found = this.list.hasValue() ? this.list.value().versions.find((version) => version.id === this.reading()) : undefined;
    return found ? versionName(found, this.now) : '';
  });

  protected choose(event: Event): void {
    const value = (event as CustomEvent<{ value?: string }>).detail?.value;
    this.failed.set(false);
    this.chosen.set(value || NOW);
  }

  protected async restore(): Promise<void> {
    const id = this.reading();
    if (!id || this.busy()) return;
    this.busy.set(true);
    this.failed.set(false);
    try {
      await this.material.restoreVersion(this.workId(), this.document(), id);
      this.restored.emit();
    } catch {
      this.failed.set(true);
    } finally {
      this.busy.set(false);
    }
  }
}
