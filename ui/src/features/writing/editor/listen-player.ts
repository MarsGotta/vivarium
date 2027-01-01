import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton, KiDivider, KiIcon, KiIconButton, KiMenu, KiMenuGroup, KiMenuItem, KiProgress } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { SpeechVoice } from '../../../engine/bindings';
import { ListenStore } from '../../../state/language/listen.store';
import { Waits } from '../../../shared/waits';

/** The value of the menu's last item, which is not a voice. */
const MORE_VOICES = ':more-voices';
const SPEEDS = [0.75, 0.9, 1, 1.1, 1.25, 1.5];
const regions = new Intl.DisplayNames('es', { type: 'region' });
const numbers = new Intl.NumberFormat('es');

@Component({
  selector: 'vv-listen-player',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDivider, KiIcon, KiIconButton, KiMenu, KiMenuGroup, KiMenuItem, KiProgress, Waits],
  templateUrl: './listen-player.html',
  styleUrl: './listen-player.css',
  host: { '(window:focus)': 'refreshVoices()' },
})
export class ListenPlayer {
  protected readonly listen = inject(ListenStore);
  protected readonly copy = es.listen;
  protected readonly speeds = SPEEDS;
  protected readonly moreVoices = MORE_VOICES;
  protected readonly count = computed(() => {
    const state = this.listen.session();
    if (!state) return '';
    return fill(state.paused ? this.copy.paused : this.copy.sentence, {
      index: String(state.index + 1),
      count: String(state.count),
    });
  });
  protected readonly voiceMenuLabel = computed(() =>
    this.listen.voices().some((voice) => voice.language.startsWith('es-')) ? this.copy.spanishVoices : this.copy.voices,
  );

  protected speedText(speed: number): string {
    return `${numbers.format(speed)}×`;
  }

  protected region(voice: SpeechVoice): string | undefined {
    const region = new Intl.Locale(voice.language).region;
    return region ? regions.of(region) : undefined;
  }

  protected chooseVoice(event: Event): void {
    const { value } = (event as CustomEvent<{ value: string }>).detail;
    if (value === MORE_VOICES) void this.listen.openVoiceSettings();
    else void this.listen.choose({ voice: value });
  }

  /** The window came back from System Settings: the list may hold the voices the author downloaded. */
  protected refreshVoices(): void {
    if (this.listen.session()) void this.listen.refreshVoices();
  }

  protected chooseSpeed(event: Event): void {
    const { value } = (event as CustomEvent<{ value: string }>).detail;
    void this.listen.choose({ speed: Number(value) });
  }
}
