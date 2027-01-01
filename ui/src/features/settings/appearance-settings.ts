import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiSlider } from '@kimen/angular';
import { es } from '../../copy/es';
import type { Appearance, Font, Width } from '../../engine/bindings';
import { sizeAt, ZOOM, zoomOf } from '../../rules/text';
import { AppearanceStore } from '../../state/library/appearance.store';
import { TextStore } from '../../state/library/text.store';
import { Segments, type Segment } from '../../shared/segments';

/** What each font's own name is written in. */
const FAMILY: Readonly<Record<Font, string | null>> = { literata: 'var(--vv-font-prose)', georgia: 'Georgia, serif', sans: null };

/**
 * The «Apariencia» panel of AjustesSecciones.dc.html: the theme, and the font and width of the text and how large what the
 * app is (a slider since 27 December, where the board draws three sizes; since 29 December it moves everything).
 */
@Component({
  selector: 'vv-appearance-settings',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiSlider, Segments],
  templateUrl: './appearance-settings.html',
  styleUrl: './panel.css',
})
export class AppearanceSettings {
  protected readonly appearance = inject(AppearanceStore);
  protected readonly text = inject(TextStore);
  protected readonly copy = es.settings;
  protected readonly themes: readonly Segment<Appearance>[] = [
    { value: 'light', label: this.copy.light },
    { value: 'dark', label: this.copy.dark },
    { value: 'system', label: this.copy.system },
  ];
  protected readonly fonts: readonly Segment<Font>[] = [
    { value: 'literata', label: this.copy.fonts.literata, font: FAMILY.literata },
    { value: 'georgia', label: this.copy.fonts.georgia, font: FAMILY.georgia },
    { value: 'sans', label: this.copy.fonts.sans, font: FAMILY.sans },
  ];
  protected readonly widths: readonly Segment<Width>[] = [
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

  /**
   * While the pointer holds the thumb, this window keeps its zoom: zooming it would move the slider from under the hand. The main
   * window follows each step, and this one takes the size when she lets go.
   */
  protected holdWindow(): void {
    const released = new AbortController();
    const release = (): void => {
      released.abort();
      void this.text.holdZoom(false).catch(() => undefined);
    };
    for (const event of ['pointerup', 'pointercancel', 'blur']) window.addEventListener(event, release, { signal: released.signal });
    void this.text.holdZoom(true).catch(() => undefined);
  }
}
