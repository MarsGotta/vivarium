import { ChangeDetectionStrategy, Component, booleanAttribute, ElementRef, Injector, afterNextRender, computed, effect, inject, input, output, signal, untracked, viewChild } from '@angular/core';
import { KiTextarea } from '@kimen/angular';
import { focusInside } from './focus';
import { hideTargets, referenceTo, type TextLink, writeTargets } from '../../../rules/properties';
import { RootPageStore } from '../../../state/root-page.store';
import { RootPick } from './root-pick';

/** A sentence or a paragraph written where it stands: saved as she types, Enter makes a paragraph and Esc leaves it. */
/** The «[[» or «@» just typed, by where it starts and ends. */
function triggerAt(value: string, event: Event): { from: number; to: number } | null {
  const field = event.composedPath()[0];
  const to = field instanceof HTMLTextAreaElement ? field.selectionStart : value.length;
  const typed = /(\[\[|(?<!\S)@)$/.exec(value.slice(0, to));
  return typed ? { from: typed.index, to } : null;
}

@Component({
  selector: 'vv-value-text',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiTextarea, RootPick],
  template: `<ki-textarea #field [label]="label()" [labelHidden]="true" [placeholder]="placeholder()" [value]="shown()" [rows]="rows()"
    [readonly]="readonly()" (input)="input_($event)" (keydown.escape)="leave($event)" (focusin)="focused.set(true)" (focusout)="away()" />
    @if (linking() !== null) {
      <vv-root-pick (chosen)="link($event)" (closed)="linking.set(null)" />
    }`,
  styles: `
    :host { display: block; }
    ki-textarea {
      --ki-textarea-border-block-start-width: 0; --ki-textarea-border-block-end-width: 0;
      --ki-textarea-border-inline-start-width: 0; --ki-textarea-border-inline-end-width: 0;
      --ki-textarea-rest-bg: transparent; --ki-textarea-hover-bg: transparent; --ki-textarea-focus-bg: transparent;
      --ki-textarea-padding-inline: 0; --ki-textarea-padding-block: 0;
      --ki-textarea-rest-fg: var(--vv-value-color, var(--vv-ink)); --ki-textarea-fg: var(--vv-value-color, var(--vv-ink));
      --ki-textarea-font-size: var(--vv-value-size, calc(14px * var(--vv-text-scale, 1)));
    }
    ki-textarea::part(textarea) { font-weight: var(--vv-value-weight, 400); font-family: var(--vv-value-family, var(--ki-typography-family-body)); line-height: var(--vv-value-leading, calc(20px * var(--vv-text-scale, 1))); }
  `,
})
export class ValueText {
  readonly words = input.required<string>();
  readonly label = input.required<string>();
  readonly placeholder = input('');
  readonly readonly = input(false);
  readonly autofocus = input(false);
  /** About how many characters a line of the field holds, for its height. */
  readonly measure = input(34);
  /** Whether «[[» and «@» offer the roots to link. */
  readonly linkable = input(true, { transform: booleanAttribute });
  readonly typed = output<string>();
  readonly left = output<void>();
  private readonly field = viewChild('field', { read: ElementRef<HTMLElement> });
  private readonly injector = inject(Injector);
  protected readonly shown = signal('');
  protected readonly focused = signal(false);
  protected readonly rows = computed(() => Math.max(1, this.shown().split('\n').reduce((all, line) => all + Math.max(1, Math.ceil(line.length / this.measure())), 0)));

  private readonly page = inject(RootPageStore);
  private links: TextLink[] = [];
  /** Where «[[» or «@» was typed, while its list is open. */
  protected readonly linking = signal<{ readonly from: number; readonly to: number } | null>(null);

  constructor() {
    // What the file says, unless she is writing here: a save never moves the cursor nor takes back what she typed since.
    effect(() => {
      const words = this.words();
      if (untracked(this.focused)) return;
      const read = hideTargets(words);
      this.links = read.links;
      this.shown.set(read.shown);
    });
    afterNextRender(() => {
      if (this.autofocus()) this.focus();
    }, { injector: this.injector });
  }

  focus(): void {
    focusInside(() => this.field()?.nativeElement, 'textarea');
  }

  protected input_(event: Event): void {
    const value = (event.target as HTMLElement & { value?: string }).value;
    if (typeof value !== 'string') return;
    this.say(value);
    this.linking.set(this.linkable() && !this.readonly() ? triggerAt(value, event) : null);
  }

  private say(value: string): void {
    this.shown.set(value);
    this.typed.emit(writeTargets(value, this.links));
  }

  protected link(id: string): void {
    const at = this.linking();
    const name = this.page.catalogue().find((root) => root.id === id)?.name;
    this.linking.set(null);
    if (!at || !name) return;
    this.links = [...this.links, { words: name, target: referenceTo(this.page.rootId(), id) }];
    this.say(`${this.shown().slice(0, at.from)}[[${name}]]${this.shown().slice(at.to)}`);
    this.focus();
  }

  protected away(): void {
    this.focused.set(false);
    this.left.emit();
  }

  protected leave(event: Event): void {
    event.stopPropagation();
    (document.activeElement as HTMLElement | null)?.blur();
  }
}
