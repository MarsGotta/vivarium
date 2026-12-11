import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { es } from '../../copy/es';
import type { Appearance, Font, Width } from '../../engine/bindings';
import { AppearanceStore } from '../../state/appearance.store';
import { TextStore } from '../../state/text.store';

interface Choice<T> {
  value: T;
  label: string;
}

/** The «Apariencia» panel of AjustesSecciones.dc.html: the theme, and the font, width and size of the text. */
@Component({
  selector: 'vv-appearance-settings',
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './appearance-settings.html',
  styleUrl: './panel.css',
})
export class AppearanceSettings {
  protected readonly appearance = inject(AppearanceStore);
  protected readonly text = inject(TextStore);
  protected readonly copy = es.settings;
  protected readonly themes: readonly Choice<Appearance>[] = [
    { value: 'light', label: this.copy.light },
    { value: 'dark', label: this.copy.dark },
    { value: 'system', label: this.copy.system },
  ];
  protected readonly fonts: readonly Choice<Font>[] = [
    { value: 'literata', label: this.copy.fonts.literata },
    { value: 'georgia', label: this.copy.fonts.georgia },
    { value: 'sans', label: this.copy.fonts.sans },
  ];
  protected readonly widths: readonly Choice<Width>[] = [
    { value: 'narrow', label: this.copy.widths.narrow },
    { value: 'medium', label: this.copy.widths.medium },
    { value: 'wide', label: this.copy.widths.wide },
  ];
  protected readonly sizes: readonly number[] = [17, 18, 20];

  protected fontFamily(font: Font): string | null {
    return { literata: 'var(--vv-font-prose)', georgia: 'Georgia, serif', sans: null }[font];
  }
}
