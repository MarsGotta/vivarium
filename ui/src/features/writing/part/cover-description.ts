import { ChangeDetectionStrategy, Component, DestroyRef, ElementRef, afterNextRender, inject, output, viewChild } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../../copy/es';
import { CoverStore } from '../../../state/writing/cover.store';
import { EditorSessionStore } from '../../../state/writing/editor-session.store';

/** How long after the last key the words are written. */
const PAUSE_MS = 500;

/** «Describe la imagen»: the card where the author says what the header image shows. It saves by itself; «Listo» closes it. */
@Component({
  selector: 'vv-cover-description',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  template: `
    <div class="vv-pop vv-cover-describe" role="dialog" [attr.aria-label]="copy.describeDialog" (keydown.escape)="close($event)">
      <b>{{ copy.describeTitle }}</b>
      <span>{{ copy.describeHelp }}</span>
      <textarea #field rows="2" [value]="initial" [attr.aria-label]="copy.describeLabel" (input)="typed()" (blur)="save()" (keydown.enter)="$event.preventDefault()"></textarea>
      <ki-button variant="secondary" size="xs" (click)="close($event)">{{ copy.done }}</ki-button>
    </div>
  `,
})
export class CoverDescription {
  private readonly session = inject(EditorSessionStore);
  private readonly covers = inject(CoverStore);
  protected readonly copy = es.cover;
  /** The part these words are for: they are written for it or not at all. */
  private readonly part = this.session.current()?.id ?? null;
  protected readonly initial = this.covers.words(this.part);
  private readonly field = viewChild.required<ElementRef<HTMLTextAreaElement>>('field');
  private words = this.initial;
  private timer: ReturnType<typeof setTimeout> | undefined;
  readonly closed = output<void>();

  constructor() {
    afterNextRender(() => this.field().nativeElement.focus());
    inject(DestroyRef).onDestroy(() => this.save());
  }

  protected typed(): void {
    // Line breaks pasted in are spaces: the words are one line of the part's front matter.
    this.words = this.field().nativeElement.value.replace(/\s*[\r\n]+\s*/g, ' ');
    this.covers.keep(this.part, this.words);
    clearTimeout(this.timer);
    this.timer = setTimeout(() => this.save(), PAUSE_MS);
  }

  protected save(): void {
    clearTimeout(this.timer);
    this.covers.describe(this.part, this.words);
  }

  protected close(event: Event): void {
    event.preventDefault();
    event.stopPropagation();
    this.save();
    this.closed.emit();
  }
}
