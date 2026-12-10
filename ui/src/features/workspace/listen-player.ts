import { ChangeDetectionStrategy, Component, ElementRef, Injector, afterNextRender, computed, inject, signal, viewChild } from '@angular/core';
import { KiButton, KiIcon, KiIconButton, KiProgress } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { SpeechVoice } from '../../engine/bindings';
import { ListenStore } from '../../state/listen.store';

type Menu = 'voice' | 'speed';
const SPEEDS = [0.75, 0.9, 1, 1.1, 1.25, 1.5];
const regions = new Intl.DisplayNames('es', { type: 'region' });
const numbers = new Intl.NumberFormat('es');

@Component({
  selector: 'vv-listen-player',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton, KiProgress],
  templateUrl: './listen-player.html',
  styleUrl: './listen-player.css',
  host: {
    '(document:pointerdown)': 'closeOutside($event)',
    '(document:keydown.escape)': 'closeMenu(true)',
  },
})
export class ListenPlayer {
  private readonly root = inject<ElementRef<HTMLElement>>(ElementRef);
  private readonly injector = inject(Injector);
  private readonly menuElement = viewChild<ElementRef<HTMLElement>>('choices');
  private readonly voiceTrigger = viewChild('voiceTrigger', { read: ElementRef<HTMLElement> });
  private readonly speedTrigger = viewChild('speedTrigger', { read: ElementRef<HTMLElement> });
  protected readonly listen = inject(ListenStore);
  protected readonly copy = es.listen;
  protected readonly menu = signal<Menu | null>(null);
  protected readonly speeds = SPEEDS;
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

  protected toggleMenu(kind: Menu): void {
    if (this.menu() === kind) {
      this.closeMenu(true);
      return;
    }
    this.menu.set(kind);
    afterNextRender(() => {
      const menu = this.menuElement()?.nativeElement;
      (menu?.querySelector<HTMLButtonElement>('[data-active]') ?? menu?.querySelector('button'))?.focus();
    }, { injector: this.injector });
  }

  protected closeOutside(event: PointerEvent): void {
    if (!event.composedPath().includes(this.root.nativeElement)) this.closeMenu(false);
  }

  protected closeMenu(restore: boolean): void {
    const menu = this.menu();
    this.menu.set(null);
    if (restore && menu) (menu === 'voice' ? this.voiceTrigger() : this.speedTrigger())?.nativeElement.focus();
  }

  protected chooseVoice(voice: string): void {
    this.closeMenu(true);
    void this.listen.choose({ voice });
  }

  protected chooseSpeed(speed: number): void {
    this.closeMenu(true);
    void this.listen.choose({ speed });
  }
}
