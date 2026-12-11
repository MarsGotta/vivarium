import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiIcon, KiTooltip } from '@kimen/angular';
import { es } from '../../copy/es';
import { Engine } from '../../engine/engine.service';
import { PracticeStore } from '../../state/practice.store';
import { SpaceStore } from '../../state/space.store';
import { VoiceStore } from '../../state/voice.store';
import { WorkStore } from '../../state/work.store';

/**
 * The foot of the navigator, as Navegador draws it: under the author space's name, the author's voice, the
 * practice guide and the settings.
 */
@Component({
  selector: 'vv-navigator-footer',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiTooltip],
  templateUrl: './navigator-footer.html',
  styleUrl: './navigator-footer.css',
})
export class NavigatorFooter {
  private readonly engine = inject(Engine);
  private readonly space = inject(SpaceStore);
  private readonly voice = inject(VoiceStore);
  private readonly practice = inject(PracticeStore);
  private readonly work = inject(WorkStore);
  protected readonly copy = es.library;
  protected readonly label = es.navigator.footerLabel;
  protected readonly guide = es.practice.guide;
  protected readonly hint = es.practice.hint;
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

  /** The guide takes the window as the voice does: what was typed is saved first, and the work comes back as it was. */
  protected async openGuide(): Promise<void> {
    if (!await this.work.flushPending()) return;
    const open = this.work.current();
    if (open) await this.work.openBranch(open.id);
    await this.practice.show('practiceGuide');
  }

  protected openSettings(): void {
    void this.engine.openSettings();
  }
}
