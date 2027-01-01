import { ChangeDetectionStrategy, Component, computed, inject, input, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import { folderName } from '../../rules/library/library';
import { SpaceStore } from '../../state/library/space.store';

/** The question of a space that keeps no versions: «Guardar versiones en …», answered with «Permitir» or «Ahora no». */
@Component({
  selector: 'vv-versions-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  templateUrl: './versions-card.html',
  styleUrl: './versions-card.css',
})
export class VersionsCard {
  readonly path = input.required<string>();
  private readonly space = inject(SpaceStore);
  /** Only a space that keeps no versions and was not answered asks. */
  protected readonly asking = computed(() => {
    const status = this.space.status();
    return status?.kind === 'space' && status.versions === 'ask';
  });
  protected readonly copy = es.library.versions;
  protected readonly failed = signal(false);
  protected readonly title = computed(() => this.copy.title.replace('{folder}', folderName(this.path())));

  protected async allow(): Promise<void> {
    await this.answer(() => this.space.startVersions());
  }

  protected async later(): Promise<void> {
    await this.answer(() => this.space.declineVersions());
  }

  private async answer(ask: () => Promise<void>): Promise<void> {
    this.failed.set(false);
    try {
      await ask();
    } catch {
      this.failed.set(true);
    }
  }
}
