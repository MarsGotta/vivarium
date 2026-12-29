import { ChangeDetectionStrategy, Component, ElementRef, Injector, afterNextRender, computed, effect, inject, input, output, signal, untracked, viewChildren } from '@angular/core';
import { focusInside } from './focus';
import { KiInput } from '@kimen/angular';
import { es } from '../../../copy/es';

/** Several things, one per line: Enter adds a line and deleting an empty one takes it away. */
@Component({
  selector: 'vv-value-list',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiInput],
  template: `
    @for (line of lines(); track $index) {
      <ki-input #field size="sm" [label]="label()" [labelHidden]="true" [value]="line" (input)="change($index, $event)"
        (keydown.enter)="after($index, $event)" (keydown.backspace)="gone($index, $event)" />
    }
    <ki-input #next size="sm" [label]="copy.another" [labelHidden]="true" [placeholder]="copy.another" [value]="''" (keydown.enter)="append($event)" (focusout)="append($event)" />
  `,
  host: { '(focusin)': 'focusIs(true)', '(focusout)': 'focusIs(false)' },
  styles: `
    :host { display: flex; flex-direction: column; }
    /* Each line reads as a line of text (EstadosPropiedades «Lista»); the focus ring still says where she is. */
    ki-input { --ki-input-rest-border: transparent; --ki-input-hover-border: transparent; --ki-input-outlined-border: transparent; --ki-input-rest-bg: transparent; --ki-input-outlined-bg: transparent; --ki-input-hover-bg: transparent; --ki-input-focus-bg: transparent; --ki-input-sm-padding-inline: 0; --ki-input-sm-text-padding-inline: 0; --ki-input-sm-height: 24px; }
  `,
})
export class ValueList {
  readonly words = input.required<readonly string[]>();
  readonly label = input.required<string>();
  readonly autofocus = input(false);
  readonly changed = output<string[]>();
  protected readonly copy = es.rootPage.properties;
  protected readonly lines = signal<readonly string[]>([]);
  private focused = false;
  private readonly fields = viewChildren('field', { read: ElementRef<HTMLElement> });
  private readonly next = viewChildren('next', { read: ElementRef<HTMLElement> });
  private readonly injector = inject(Injector);
  private readonly joined = computed(() => this.words().filter((word) => word !== '').join('\n'));

  constructor() {
    // The file's lines, unless what she is typing already says the same: the cursor is never moved by a save.
    effect(() => {
      const saved = this.joined();
      untracked(() => {
        if (!this.focused && this.lines().filter((line) => line !== '').join('\n') !== saved) this.lines.set(saved ? saved.split('\n') : []);
      });
    });
    afterNextRender(() => {
      if (this.autofocus()) this.focus(this.lines().length);
    }, { injector: this.injector });
  }

  private focus(index: number): void {
    afterNextRender(() => {
      focusInside(() => this.fields()[index]?.nativeElement ?? this.next()[0]?.nativeElement, 'input');
    }, { injector: this.injector });
  }

  protected focusIs(here: boolean): void {
    this.focused = here;
  }

  private typedIn(event: Event): string {
    return (event.target as HTMLElement & { value?: string }).value ?? '';
  }

  private say(lines: readonly string[]): void {
    this.lines.set(lines);
    this.changed.emit(lines.filter((line) => line.trim() !== ''));
  }

  protected change(index: number, event: Event): void {
    this.say(this.lines().map((line, at) => (at === index ? this.typedIn(event) : line)));
  }

  protected after(index: number, event: Event): void {
    event.preventDefault();
    this.lines.update((lines) => [...lines.slice(0, index + 1), '', ...lines.slice(index + 1)]);
    this.focus(index + 1);
  }

  protected gone(index: number, event: Event): void {
    if (this.lines()[index] !== '') return;
    event.preventDefault();
    this.say(this.lines().filter((_, at) => at !== index));
    this.focus(Math.max(0, index - 1));
  }

  protected append(event: Event): void {
    const value = this.typedIn(event).trim();
    if (!value) return;
    (event.target as HTMLElement & { value: string }).value = '';
    this.say([...this.lines(), value]);
  }
}
