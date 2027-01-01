import { ChangeDetectionStrategy, Component, inject, signal } from '@angular/core';
import { KiOption, KiSelect } from '@kimen/angular';
import { es } from '../../copy/es';
import { DictationStore } from '../../state/language/dictation.store';

/** The languages the shipped model understands, as the engine knows them, by their Spanish names. */
const LANGUAGES = (Object.keys(es.dictation.languages) as (keyof typeof es.dictation.languages)[])
  .map((code) => ({ code, name: es.dictation.languages[code] }))
  .sort((a, b) => a.name.localeCompare(b.name, 'es'));

/** The «Idioma» row of the Dictado section. It is only shown once the model is downloaded. */
@Component({
  selector: 'vv-dictation-language',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiOption, KiSelect],
  templateUrl: './dictation-language.html',
  styleUrl: './dictation-rows.css',
})
export class DictationLanguage {
  protected readonly dictation = inject(DictationStore);
  protected readonly copy = es.dictation;
  protected readonly languages = LANGUAGES;
  protected readonly failed = signal(false);

  protected async choose(event: Event): Promise<void> {
    const language = (event.currentTarget as HTMLSelectElement).value;
    if (!language || language === this.dictation.settings().language) return;
    this.failed.set(false);
    try {
      await this.dictation.choose({ ...this.dictation.settings(), language });
    } catch {
      this.failed.set(true);
    }
  }
}
