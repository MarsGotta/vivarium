import { ChangeDetectionStrategy, Component, booleanAttribute, computed, inject, input } from '@angular/core';
import { addToRoot as copy } from '../../copy/add-to-root';
import { fill } from '../../copy/es';
import type { RootFact } from '../../engine/bindings';
import { AddToRoot } from '../../state/roots/add-to-root.store';
import { RootStore } from '../../state/roots/root.store';
import { WorkStore } from '../../state/writing/work.store';
import { CentreStore } from '../../state/shell/centre.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';

/**
 * What a root keeps from the texts under one of its headings (AnadirRaizFicha): the words and where they come from, with
 * whether that part is still a draft. «Ir a» is the source itself.
 */
@Component({
  selector: 'vv-root-kept',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    @for (fact of facts(); track $index) {
      <div class="fact" [class.washed]="!plain()">
        <p>{{ fact.quoted ? '«' + fact.text + '»' : fact.text }}</p>
        <p class="from">
          @if (!plain()) {
            <span class="vv-st" [attr.data-st]="fact.draft ? 'bor' : 'pub'"></span>
          }
          @if (fact.document; as document) {
            <button type="button" (click)="go(document)">{{ from(fact) }}</button>
          } @else {
            <span>{{ fact.source }}</span>
          }
          <span>{{ said(fact) }}</span>
        </p>
      </div>
    }
  `,
  styles: `
    :host { display: contents; }
    .fact { margin: 8px 0 2px; }
    .washed { padding: 10px 12px; border-radius: 8px; background: var(--vv-moss-wash); }
    p { margin: 0; white-space: pre-wrap; }
    .fact:not(.washed) p:first-child { font-family: var(--vv-font-prose); font-size: calc(14px * var(--vv-text-scale, 1)); line-height: calc(22px * var(--vv-text-scale, 1)); color: var(--vv-ink-2); }
    .from { display: flex; align-items: center; gap: 8px; margin-top: 4px; font-size: calc(12px * var(--vv-text-scale, 1)); color: var(--vv-ink-3); }
    button { padding: 0; border: 0; background: none; font: inherit; color: var(--vv-moss); }
    .washed button { text-decoration: underline; }
  `,
})
export class RootKept {
  readonly field = input.required<string>();
  readonly plain = input(false, { transform: booleanAttribute });
  private readonly roots = inject(RootStore);
  private readonly work = inject(WorkStore);
  private readonly centre = inject(CentreStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly additions = inject(AddToRoot);
  protected readonly facts = computed(() => (this.roots.kept.hasValue() ? this.roots.kept.value() : []).filter((fact) => fact.heading === this.field()));

  /** «De 8 (III)» for a part of the work, and any other source by its name. */
  protected from(fact: RootFact): string {
    const part = this.openWork.work()?.nodes.find((node) => node.id === fact.document);
    return part ? fill(copy.from, { label: part.code }) : fact.source;
  }

  /** «borrador · añadido ahora», with what of it is true of this fact. */
  protected said(fact: RootFact): string {
    const root = this.roots.view()?.summary.id ?? '';
    return [fact.draft && copy.draft, fact.fromAi && copy.fromAi, this.additions.isNew(root, fact.text) && copy.addedNow].filter(Boolean).join(' · ');
  }

  protected go(document: string): void {
    if (document.startsWith('canon/')) void this.centre.goTo({ kind: 'view', view: 'canon', lines: { document: document.slice('canon/'.length) } });
    else void this.work.openBranch(document);
  }
}
