import { ChangeDetectionStrategy, Component, computed, DestroyRef, effect, ElementRef, inject, input, signal } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { es } from '../../../copy/es';
import { barHeights, elapsed } from '../../../rules/language/dictation';
import { DictationStore } from '../../../state/language/dictation.store';

/**
 * The microphone of a text field, as MenusEscribir draws it: a quiet icon button that, while this field is
 * being dictated into, shows the level bars, how long it has listened and «Detener». It dictates into the
 * field it is given, never into the last one the author touched. The words stay in the field to be reviewed.
 */
@Component({
  selector: 'vv-dictate-button',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton],
  templateUrl: './dictate-button.html',
  styleUrl: './dictate-button.css',
  // The field around it reads this to draw its ring while it listens, as MenusEscribir draws it.
  host: { '[attr.data-listening]': 'mine()' },
})
export class DictateButton {
  /**
   * The field this button dictates into: a text field, or an element that holds one. Without it, the Kimen field whose slot the
   * button is in, by itself or in a row with others.
   */
  readonly field = input<HTMLElement | null>(null);
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
  protected readonly dictation = inject(DictationStore);
  protected readonly copy = es.dictation;
  private readonly now = signal(Date.now());
  protected readonly mine = computed(() => this.dictation.active() && this.dictation.owner() === this.host);
  protected readonly listening = computed(() => this.mine() && this.dictation.phase() === 'listening');
  protected readonly bars = computed(() => barHeights(this.dictation.levels()));
  protected readonly clock = computed(() => elapsed(this.now() - this.dictation.startedAt()));

  protected start(): void {
    this.dictation.toggle(this.host, this.field() ?? this.host.closest('[slot]')?.parentElement ?? null);
  }

  constructor() {
    inject(DestroyRef).onDestroy(() => this.dictation.release(this.host));
    effect((onCleanup) => {
      if (!this.listening()) return;
      this.now.set(Date.now());
      const tick = setInterval(() => this.now.set(Date.now()), 250);
      onCleanup(() => clearInterval(tick));
    });
  }
}
