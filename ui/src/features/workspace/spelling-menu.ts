import { ChangeDetectionStrategy, Component, ElementRef, Injector, afterNextRender, inject, output, signal, viewChild } from '@angular/core';
import { es } from '../../copy/es';
import type { SpellingTarget } from '../../editor/spelling-marks';
import { SpellingStore } from '../../state/spelling.store';

@Component({
  selector: 'vv-spelling-menu',
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './spelling-menu.html',
  styleUrl: './spelling-menu.css',
  host: {
    '(document:keydown.escape)': 'dismiss(true)',
    '(document:pointerdown)': 'closeOutside($event)',
  },
})
export class SpellingMenu {
  protected readonly copy = es.spelling;
  protected readonly target = signal<SpellingTarget | null>(null);
  protected readonly failed = signal(false);
  readonly restoreFocus = output<void>();
  private readonly item = viewChild<ElementRef<HTMLButtonElement>>('item');
  private readonly injector = inject(Injector);
  private readonly spelling = inject(SpellingStore);

  open(target: SpellingTarget): void {
    this.failed.set(false);
    this.target.set(target);
    afterNextRender(() => this.item()?.nativeElement.focus(), { injector: this.injector });
  }

  dismiss(restore = false): void {
    if (!this.target()) return;
    this.target.set(null);
    if (restore) this.restoreFocus.emit();
  }

  protected closeOutside(event: PointerEvent): void {
    if (!(event.target instanceof Element) || !event.target.closest('.spelling-menu')) this.dismiss();
  }

  protected async keep(word: string): Promise<void> {
    this.dismiss(true);
    this.failed.set(!await this.spelling.change({ kind: 'add', word }));
  }
}
