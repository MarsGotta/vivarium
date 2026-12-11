import { ChangeDetectionStrategy, Component, inject, resource, signal } from '@angular/core';
import { KiButton, KiStatus } from '@kimen/angular';
import { es } from '../../copy/es';
import { Engine } from '../../engine/engine.service';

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
  private readonly changed = signal(0);
  protected readonly copy = es.settings;
  protected readonly folder = resource({
    params: () => this.changed(),
    loader: () => this.engine.spaceFolder(),
  });
  protected readonly notice = signal<string | null>(null);

  constructor() {
    void this.engine.onSpaceChanged(() => this.changed.update((count) => count + 1)).catch(() => undefined);
  }

  /** Opens another folder the way the first launch picks one: nothing is moved or created in either. */
  protected async choose(): Promise<void> {
    this.notice.set(null);
    try {
      const folder = await this.engine.pickAuthorFolder();
      if (!folder) return;
      const status = await this.engine.changeSpace(folder);
      if (status.kind === 'notASpace') this.notice.set(this.copy.notASpace);
    } catch {
      this.notice.set(this.copy.spaceFailed);
    }
  }
}
