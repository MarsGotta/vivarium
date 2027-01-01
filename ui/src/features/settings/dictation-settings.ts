import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { progressOf, sizeOf } from '../../rules/language/dictation';
import { DictationStore } from '../../state/language/dictation.store';
import { DictationLanguage } from './dictation-language';
import { DictationShortcut } from './dictation-shortcut';

/** The Dictado section of Settings, as AjustesSecciones.dc.html draws it, with what does not work left out. */
@Component({
  selector: 'vv-dictation-settings',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [DictationLanguage, DictationShortcut, KiButton],
  templateUrl: './dictation-settings.html',
  styleUrl: './dictation-settings.css',
})
export class DictationSettings {
  protected readonly dictation = inject(DictationStore);
  protected readonly copy = es.dictation;
  protected readonly settingsCopy = es.settings;
  protected readonly progress = progressOf;

  /** The language dictation writes in, by its name: shown as it is until the model that can change it is there. */
  protected languageName(): string {
    const code = this.dictation.settings().language;
    const name = (this.copy.languages as Record<string, string>)[code] ?? code;
    return name.charAt(0).toLocaleUpperCase('es') + name.slice(1);
  }

  protected withSize(template: string, total: number): string {
    return fill(template, { size: sizeOf(total) });
  }
}
