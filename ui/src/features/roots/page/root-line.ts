import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { es } from '../../../copy/es';
import { RootPageStore } from '../../../state/roots/root-page.store';
import { ValueText } from './value-text';

/** «En una línea»: what the preview and the AI say the root is. */
@Component({
  selector: 'vv-root-line',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [ValueText],
  template: `@if (page.page()) {
    <vv-value-text [label]="copy.description" [placeholder]="copy.descriptionHint" [words]="words()" [linkable]="false" [measure]="80" (typed)="say($event)" />
  }`,
  styles: `
    :host { display: block; max-width: calc(660px * var(--vv-text-scale, 1)); font-family: var(--vv-font-prose); color: var(--vv-ink-2); --vv-value-color: var(--vv-ink-2); font-weight: 400; min-height: 26px; }
    vv-value-text { --vv-value-family: var(--vv-font-prose); --vv-value-size: calc(16px * var(--vv-text-scale, 1)); --vv-value-leading: calc(26px * var(--vv-text-scale, 1)); }
  `,
})
export class RootLine {
  protected readonly page = inject(RootPageStore);
  protected readonly copy = es.rootPage.properties;
  protected readonly words = computed(() => this.page.page()?.description ?? '');

  protected say(words: string): void {
    this.page.describe(words.replaceAll('\n', ' '));
  }
}
