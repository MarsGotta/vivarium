import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiDivider, KiIcon, KiMenu, KiMenuItem } from '@kimen/angular';
import { es } from '../../../copy/es';
import { Engine } from '../../../engine/engine.service';
import { menuWord } from '../../../rules/cloud/cloud';
import { AuthorPages } from '../../../state/shell/author-pages';
import { CloudStore } from '../../../state/cloud/cloud.store';
import { SpaceStore } from '../../../state/library/space.store';
import { VisitStore } from '../../../state/writing/visit.store';
import { EditorSessionStore } from '../../../state/writing/editor-session.store';

/**
 * The foot of the lateral, as PropLateral draws it: the author space's name, which opens a menu with the library, the author's
 * voice, the practice guide and the settings. They belong to the space, not to the work that is open.
 */
@Component({
  selector: 'vv-navigator-footer',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiDivider, KiIcon, KiMenu, KiMenuItem],
  templateUrl: './navigator-footer.html',
  styleUrl: './navigator-footer.css',
})
export class NavigatorFooter {
  private readonly engine = inject(Engine);
  private readonly space = inject(SpaceStore);
  private readonly pages = inject(AuthorPages);
  private readonly visit = inject(VisitStore);
  private readonly session = inject(EditorSessionStore);
  private readonly cloud = inject(CloudStore);
  protected readonly copy = es.navigator;
  protected readonly cloudName = es.cloud.title;
  protected readonly cloudWord = computed(() => menuWord(this.cloud.status()));
  protected readonly label = es.navigator.footerLabel;
  protected readonly voiceName = es.library.voice;
  protected readonly settingsName = es.library.settings;
  protected readonly guide = es.practice.guide;
  protected readonly hint = es.practice.hint;
  protected readonly author = computed(() => {
    const status = this.space.status();
    return status?.kind === 'space' ? status.folder : '';
  });
  /** The first letters of the space's name, as the drawing's avatar. */
  protected readonly initials = computed(() => this.author().split(/\s+/).filter(Boolean).slice(0, 2).map((word) => word[0]?.toUpperCase() ?? '').join(''));

  protected selected(event: Event): void {
    const { value } = (event as CustomEvent<{ value: string }>).detail;
    if (value === 'library') void this.openLibrary();
    else if (value === 'voice') void this.openVoice();
    else if (value === 'guide') void this.openGuide();
    else if (value === 'cloud') void this.openCloud();
    else if (value === 'settings') void this.engine.openSettings();
  }

  /** The library: the author's pages close first, the guide saving what was typed, so none is left over the library. */
  private async openLibrary(): Promise<void> {
    if (!await this.pages.closeAll()) return;
    await this.visit.closeWork();
  }

  /** The voice opens in the centre of the workspace, with the lateral and the bar: what was typed is saved first. */
  private async openVoice(): Promise<void> {
    if (!await this.session.flushPending()) return;
    await this.pages.showVoice();
  }

  private async openCloud(): Promise<void> {
    if (!await this.session.flushPending()) return;
    await this.pages.showCloud();
  }

  /** The guide opens in the centre too, written in the editor of every document. */
  private async openGuide(): Promise<void> {
    if (!await this.session.flushPending()) return;
    await this.pages.showPractice('practiceGuide');
  }
}
