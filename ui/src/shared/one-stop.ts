import { Directive, ElementRef, afterEveryRender, booleanAttribute, inject, input } from '@angular/core';
import { choiceAt } from '../rules/shell/arrows';

/**
 * A group of radios or of tabs drawn by hand, as one control: one stop of the Tab key, the chosen one, and the arrows go
 * round the ones that can be chosen. Moving chooses, as in any group of its kind, unless choosing writes (`moveOnly`).
 */
@Directive({ selector: '[vvOneStop]', host: { '(keydown)': 'keys($event)' } })
export class OneStop {
  readonly moveOnly = input(false, { transform: booleanAttribute });
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef);

  constructor() {
    afterEveryRender(() => this.stop());
  }

  private options(): HTMLElement[] {
    return [...this.host.nativeElement.querySelectorAll<HTMLElement>('[role="radio"], [role="tab"]')];
  }

  private stop(): void {
    const all = this.options();
    const open = all.filter(usable);
    const stop = all.find((one) => one.matches('[aria-checked="true"], [aria-selected="true"]')) ?? open[0] ?? all[0];
    for (const one of all) one.tabIndex = one === stop ? 0 : -1;
  }

  protected keys(event: KeyboardEvent): void {
    const all = this.options().filter(usable);
    const to = choiceAt(event.key, all.indexOf(event.target as HTMLElement), all.length);
    if (to === null) return;
    event.preventDefault();
    const next = all[to];
    next?.focus();
    if (!this.moveOnly()) next?.click();
  }
}

const usable = (option: HTMLElement): boolean => option.getAttribute('aria-disabled') !== 'true';
