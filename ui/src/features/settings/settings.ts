import { ChangeDetectionStrategy, Component, inject, signal } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import type { Appearance } from '../../engine/bindings';
import { AppearanceStore } from '../../state/appearance.store';
import { SpaceStore } from '../../state/space.store';
import { DictationSettings } from './dictation-settings';
import { SpellingSettingsPane } from './spelling-settings';

/** One choice of the «Tema» control, with the word the design draws for it. */
interface Theme {
  value: Appearance;
  label: string;
}

/**
 * The Settings window, as Ajustes.dc.html draws its frame and AjustesSecciones.dc.html the panels:
 * with the appearance and spelling sections.
 */
@Component({
  selector: 'vv-root',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, DictationSettings, SpellingSettingsPane],
  templateUrl: './settings.html',
  styleUrl: './settings.css',
})
export class Settings {
  protected readonly appearance = inject(AppearanceStore);
  protected readonly copy = es.settings;
  protected readonly spellingLabel = es.spelling.heading;
  protected readonly section = signal<'appearance' | 'dictation' | 'spelling'>('appearance');
  protected readonly themes: readonly Theme[] = [
    { value: 'light', label: this.copy.light },
    { value: 'dark', label: this.copy.dark },
    { value: 'system', label: this.copy.system },
  ];

  constructor() {
    void inject(SpaceStore).load();
  }
}
