import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { es } from '../../../copy/es';
import { type Kind, kindOf, latest, resolvePath, sameName } from '../../../rules/roots/properties';
import { sinceLine } from '../../../rules/roots/root-page';
import { momentWords } from '../../../rules/story/seasons';
import { RootPageStore, type RootRow } from '../../../state/roots/root-page.store';
import { ValueBoxes } from './value-boxes';
import { ValueLinks } from './value-links';
import { ValuePeople } from './value-people';
import { ValueSaid } from './value-said';

import { injectUnderstood } from './understood';

/** What a property says on the page: the last of it, with what was there before and since when. */
@Component({
  selector: 'vv-property-value',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [ValueBoxes, ValueLinks, ValuePeople, ValueSaid],
  template: `
    @switch (kind()) {
      @case ('root') {<vv-value-links [words]="lines()" />}
      @case ('who-knows') {<vv-value-people [row]="row()" />}
      @case ('text-per-root') {<vv-value-boxes [row]="row()" />}
      @default {<vv-value-said [text]="said()" />}
    }
    @if (understood(); as line) {
      <span class="understood vv-meta" role="status">{{ line }}</span>
    }
    @if (empty()) {
      <span class="hint">{{ help() }}</span>
    }
    @if (sinceLine(); as line) {
      <div class="since">
        @if (line.draft) {<span class="vv-st" data-st="bor" aria-hidden="true"></span>}
        <span>{{ line.text }}</span>
      </div>
    }
  `,
  styles: `
    :host { display: block; min-width: 0; overflow-wrap: anywhere; }
    .hint { color: var(--vv-ink-3); }
    .understood { display: block; }
    .since { display: flex; align-items: center; gap: 7px; margin-top: 2px; font-size: calc(12px * var(--vv-text-scale, 1)); line-height: 18px; color: var(--vv-ink-3); }
  `,
})
export class PropertyValue {
  readonly row = input.required<RootRow>();
  private readonly page = inject(RootPageStore);
  protected readonly kind = computed<Kind | null>(() => kindOf(this.row().property.holds));
  private readonly latest = computed(() => latest(this.page.rootId(), this.row().property, this.page.nodes()));
  protected readonly lines = computed(() => (this.latest()[0]?.now.value.words ?? []).filter((word) => word !== ''));
  protected readonly said = computed(() => {
    if (this.kind() !== 'moment') return this.lines().join('\n');
    const written = this.lines().join(' ');
    const part = this.page.nodes().find((node) => node.id === resolvePath(this.page.rootId(), written));
    return part ? [part.code, this.page.days().get(part.id)].filter(Boolean).join(' · ') : momentWords(written);
  });
  /** While her detail is open the moment is being written, and the row says what is understood too (E162). */
  protected readonly understood = injectUnderstood(() => this.row().property.name, () => this.written());
  private written(): string | undefined {
    const open = this.kind() === 'moment' && sameName(this.page.selected() ?? '', this.row().property.name);
    const words = this.lines().join(' ');
    return open && !this.page.nodes().some((node) => node.id === resolvePath(this.page.rootId(), words)) ? words : undefined;
  }
  protected readonly empty = computed(() => !this.latest().some((one) => one.now.value.words.some((word) => word !== '') || one.now.value.who));
  protected readonly help = computed(() => this.row().template?.help || es.rootPage.properties.empty);
  protected readonly sinceLine = computed(() => sinceLine(this.page.rootId(), this.row().property, this.page.nodes(), this.page.catalogue()));
}
