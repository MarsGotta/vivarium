import { ChangeDetectionStrategy, Component, computed, inject, input, output, signal } from '@angular/core';
import { KiButton, KiDivider, KiMenuGroup, KiIcon, KiInput, KiMenu, KiMenuItem } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import { branchChoices, referenceTo, resolvePath } from '../../../rules/roots/properties';
import { RootPageStore } from '../../../state/roots/root-page.store';
import { EditorSessionStore } from '../../../state/writing/editor-session.store';
import { wordsOfPart } from '../../../rules/roots/root-page';

import { injectUnderstood } from './understood';
let menus = 0;

/** A day, a month, a year, a span or a part of the text (P6): a part is chosen, anything else is written as she says it. */
@Component({
  selector: 'vv-value-moment',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDivider, KiMenuGroup, KiIcon, KiInput, KiMenu, KiMenuItem],
  template: `
    <div class="row">
      <span>{{ shown() }}</span>
      <ki-button [id]="anchor" variant="secondary" size="xs">{{ partLabel() }}<ki-icon slot="end" name="chevron-down" /></ki-button>
    </div>
    <ki-menu [anchor]="anchor" [label]="partLabel()" (ki-select)="chose($event)">
      <ki-menu-group [label]="partLabel()">
        @for (node of parts(); track node.id) {
          <ki-menu-item [value]="node.id" [shortcut]="page.days().get(node.id) ?? ''">{{ node.code }}</ki-menu-item>
        }
      </ki-menu-group>
      <ki-divider />
      <ki-menu-item value="day">{{ copy.dayField }}</ki-menu-item>
      <ki-menu-item value="year">{{ copy.yearField }}</ki-menu-item>
      <ki-menu-item value="none">{{ copy.notKnown }}</ki-menu-item>
    </ki-menu>
    @if (writing() || free()) {
      <ki-input size="sm" [label]="writingLabel()" [placeholder]="writingLabel()" [labelHidden]="true" [value]="free()" (input)="typed($event)" />
    }
    @if (understood(); as line) {
      <span class="understood vv-meta" role="status">{{ line }}</span>
    }
  `,
  styles: `
    :host { display: flex; flex-direction: column; gap: 6px; }
    .row { display: flex; align-items: center; flex-wrap: wrap; gap: 8px; }
  `,
})
export class ValueMoment {
  readonly name = input.required<string>();
  readonly words = input.required<readonly string[]>();
  readonly changed = output<string[]>();
  protected readonly page = inject(RootPageStore);
  private readonly session = inject(EditorSessionStore);
  protected readonly copy = es.rootPage.properties;
  protected readonly anchor = `vv-moment-${(menus += 1)}`;
  protected readonly writing = signal<'day' | 'year' | null>(null);
  protected readonly writingLabel = computed(() => (this.writing() === 'day' ? this.copy.dayField : this.copy.yearField));
  private readonly first = computed(() => this.words()[0] ?? '');
  private readonly branch = computed(() => this.page.nodes().find((node) => node.id === resolvePath(this.page.rootId(), this.first())) ?? null);
  protected readonly shown = computed(() => {
    const branch = this.branch();
    if (!branch) return this.first();
    return [branch.code, this.page.days().get(branch.id)].filter(Boolean).join(' · ');
  });
  protected readonly free = computed(() => (this.branch() ? '' : this.first()));
  protected readonly parts = computed(() => branchChoices(this.page.nodes(), this.session.loaded()?.view.id ?? null).slice(0, 12));

  protected readonly understood = injectUnderstood(() => this.name(), () => (this.branch() ? undefined : this.first()));

  protected readonly partLabel = computed(() => {
    const label = fill(this.copy.whenPart, wordsOfPart());
    return label.charAt(0).toUpperCase() + label.slice(1);
  });

  protected chose(event: Event): void {
    const value = (event as CustomEvent<{ value: string }>).detail.value;
    if (value === 'day' || value === 'year') {
      this.writing.set(value);
      return;
    }
    this.writing.set(null);
    this.changed.emit(value === 'none' ? [''] : [referenceTo(this.page.rootId(), value)]);
  }

  protected typed(event: Event): void {
    this.changed.emit([(event.target as HTMLElement & { value?: string }).value ?? '']);
  }
}
