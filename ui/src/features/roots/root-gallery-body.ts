import { ChangeDetectionStrategy, Component, type ElementRef, computed, effect, inject, input, output, signal, viewChild } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { RootMediaItem } from '../../engine/bindings';
import { audioRow } from '../../editor/media-audio';
import { mediaUrl } from '../../engine/media';
import { fileName } from '../../rules/roots/root-media';
import { MediaImage } from '../../shared/media-image';
import { OpenWorkStore } from '../../state/tree/open-work.store';

/** What one tile of a root's gallery shows of its file: a thumbnail, a play row for a sound, or a poster with a play mark for a film. */
@Component({
  selector: 'vv-gallery-body',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, MediaImage],
  templateUrl: './root-gallery-body.html',
  styleUrl: './root-gallery-body.css',
})
export class RootGalleryBody {
  private readonly openWork = inject(OpenWorkStore);
  readonly rootId = input.required<string>();
  readonly item = input.required<RootMediaItem>();
  /** The tile asks to be seen in the viewer. */
  readonly opened = output<Event>();
  /** A key pressed on the tile: the gallery moves it with Alt and an arrow. */
  readonly keyed = output<KeyboardEvent>();
  protected readonly copy = es.rootMedia;
  protected readonly playing = signal(false);
  protected readonly name = computed(() => fileName(this.item().file).replace(/\.[^.]+$/, ''));
  protected readonly label = computed(() => fill(this.copy.open, { file: this.item().caption || this.name() }));
  protected readonly address = computed(() => {
    const id = this.openWork.id();
    return id ? mediaUrl(id, this.rootId(), this.item().file) : null;
  });

  private readonly film = viewChild<ElementRef<HTMLVideoElement>>('film');
  private readonly audio = viewChild<ElementRef<HTMLElement>>('audio');

  constructor() {
    // A sound is the media zone's quiet audio row, drawn into its place once the address is known.
    effect(() => {
      const host = this.audio()?.nativeElement;
      const src = this.address();
      if (!host || !src) return;
      host.replaceChildren(audioRow(src, this.item().caption || this.name(), () => host.setAttribute('data-failed', '')));
    });
  }

  /** A film plays where it stands: the poster gives way to the player's own controls. */
  protected playFilm(): void {
    const film = this.film()?.nativeElement;
    if (!film) return;
    film.controls = true;
    this.playing.set(true);
    void film.play().catch(() => this.playing.set(false));
  }
}
