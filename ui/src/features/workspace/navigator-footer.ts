import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import { Engine } from '../../engine/engine.service';
import { SpaceStore } from '../../state/space.store';
import { VoiceStore } from '../../state/voice.store';
import { WorkStore } from '../../state/work.store';

/**
 * The foot of the navigator, as Navegador draws it: under the author space's name, the author's voice and the
 * settings. "Guía de práctica" is drawn too, but no screen of it exists yet, so it is not shown.
 */
@Component({
  selector: 'vv-navigator-footer',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  templateUrl: './navigator-footer.html',
  styleUrl: './navigator-footer.css',
})
export class NavigatorFooter {
  private readonly engine = inject(Engine);
  private readonly space = inject(SpaceStore);
  private readonly voice = inject(VoiceStore);
  private readonly work = inject(WorkStore);
  protected readonly copy = es.library;
  protected readonly label = es.navigator.footerLabel;
  protected readonly author = computed(() => {
    const status = this.space.status();
    return status?.kind === 'space' ? status.folder : '';
  });

  /** The voice takes the window, so what was typed is saved first. */
  protected async openVoice(): Promise<void> {
    if (!await this.work.flushPending()) return;
    // The editor is built again on coming back, from what was last read: read the open branch as it is saved now.
    const open = this.work.current();
    if (open) await this.work.openBranch(open.id);
    await this.voice.show();
  }

  protected openSettings(): void {
    void this.engine.openSettings();
  }
}
