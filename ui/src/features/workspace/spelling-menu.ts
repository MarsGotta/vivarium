import { ChangeDetectionStrategy, Component, ElementRef, Injector, afterNextRender, computed, inject, output, signal, viewChild } from '@angular/core';
import { es, fill } from '../../copy/es';
import type { SpellingTarget } from '../../editor/spelling-marks';
import type { RootType } from '../../engine/bindings';
import { SpellingStore } from '../../state/spelling.store';
import { WorkStore } from '../../state/work.store';

/** The padding of the menu, one row, and the divider, as the canvas draws them. */
const PADDING = 10;
const ROW = 26;
const DIVIDER = 9;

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
  protected readonly suggestions = signal<readonly string[]>([]);
  /** The second step of «Crear raíz…»: the type of the new root comes first. */
  protected readonly choosingType = signal(false);
  protected readonly failed = signal(false);
  protected readonly types = computed<readonly RootType[]>(() => this.work.roots.catalogue.hasValue() ? this.work.roots.catalogue.value().types : []);
  protected readonly height = computed(() => {
    if (this.choosingType()) return PADDING + ROW * (this.types().length + 1);
    const suggested = this.suggestions().length;
    return PADDING + ROW * (suggested + 3) + (suggested ? DIVIDER : 0);
  });
  protected readonly createLabel = computed(() => fill(this.copy.createRoot, { word: this.target()?.word ?? '' }));
  readonly restoreFocus = output<void>();
  readonly replace = output<{ target: SpellingTarget; text: string }>();
  private readonly item = viewChild<ElementRef<HTMLButtonElement>>('item');
  private readonly injector = inject(Injector);
  private readonly spelling = inject(SpellingStore);
  private readonly work = inject(WorkStore);
  private serial = 0;

  async open(target: SpellingTarget): Promise<void> {
    const serial = ++this.serial;
    this.failed.set(false);
    this.choosingType.set(false);
    // The guesses come first so the rows below never move under the pointer.
    const guesses = await this.spelling.suggest(target.word);
    if (serial !== this.serial) return;
    this.suggestions.set(guesses);
    this.target.set(target);
    afterNextRender(() => this.item()?.nativeElement.focus(), { injector: this.injector });
  }

  dismiss(restore = false): void {
    this.serial += 1;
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

  protected use(target: SpellingTarget, text: string): void {
    this.dismiss(true);
    this.replace.emit({ target, text });
  }

  protected async ignore(word: string): Promise<void> {
    const work = this.work.work();
    this.dismiss(true);
    if (work) this.failed.set(!await this.spelling.ignore(work.id, word));
  }

  protected chooseType(): void {
    this.choosingType.set(true);
    afterNextRender(() => this.item()?.nativeElement.focus(), { injector: this.injector });
  }

  /** The new root's form opens with the word as its name, once the editor is saved. */
  protected createRoot(word: string, kind: RootType): void {
    this.dismiss();
    void this.work.enterRoots(() => {
      this.work.roots.prepare(kind, null);
      this.work.roots.name.set(word);
      return Promise.resolve();
    });
  }
}
