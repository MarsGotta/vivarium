import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiSlider } from '@kimen/angular';
import { es } from '../../copy/es';
import type { Appearance, Font, Width } from '../../engine/bindings';
import { sizeAt, ZOOM, zoomOf } from '../../rules/text';
import { AppearanceStore } from '../../state/appearance.store';
import { TextStore } from '../../state/text.store';

interface Choice<T> {
  value: T;
  label: string;
}

/**
 * The «Apariencia» panel of AjustesSecciones.dc.html: the theme, and the font and width of the text and how large what the
 * author reads and writes is (a slider since 27 December, where the board draws three sizes).
 */
@Component({
  selector: 'vv-appearance-settings',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiSlider],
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
  protected readonly zoom = ZOOM;
  protected readonly chosenZoom = computed(() => zoomOf(this.text.size()));

  /** Every step of a drag shows at once in the windows with text. */
  protected chooseZoom(event: Event): void {
    const size = sizeAt(Number((event.target as HTMLKiSliderElement).value));
    if (size !== this.text.size()) void this.text.chooseSize(size);
  }

  protected fontFamily(font: Font): string | null {
    return { literata: 'var(--vv-font-prose)', georgia: 'Georgia, serif', sans: null }[font];
  }
}
