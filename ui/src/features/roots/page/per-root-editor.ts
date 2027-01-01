import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { KiButton, KiIcon, KiMenu, KiMenuItem } from '@kimen/angular';
import { es } from '../../../copy/es';
import { joinedBy, latest, referenceTo, resolvePath } from '../../../rules/roots/properties';
import { RootPageStore, type RootRow } from '../../../state/roots/root-page.store';
import { SinceMenu } from './since-menu';
import { ValueText } from './value-text';

let menus = 0;

/** A text for each chosen root: one box each, side by side. In a relationship they are the two it joins. */
@Component({
  selector: 'vv-per-root-editor',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiMenu, KiMenuItem, SinceMenu, ValueText],
  template: `
    @for (box of boxes(); track box.of) {
      <div class="box">
        <p class="vv-meta">{{ box.name }}</p>
        <vv-value-text [label]="box.name" [placeholder]="help()" [words]="box.words" [autofocus]="$first" (typed)="write(box, $event)" />
        @if (box.index !== null) {
          <vv-since-menu [since]="box.since" (chosen)="since(box.index, $event)" />
        }
      </div>
    }
    <ki-button [id]="anchor" variant="quaternary" size="sm"><ki-icon slot="start" name="plus" />{{ copy.addRoot }}</ki-button>
    <ki-menu [anchor]="anchor" [label]="copy.addRoot" (ki-select)="add($event)">
      @for (one of candidates(); track one.of) {
        <ki-menu-item [value]="one.of">{{ one.name }}</ki-menu-item>
      }
    </ki-menu>
  `,
  styles: `
    :host { display: flex; align-self: stretch; flex-direction: column; gap: 8px; align-items: flex-start; }
    .box { align-self: stretch; padding: 12px; border: 1px solid var(--vv-line); border-radius: 12px; background: var(--vv-raised); display: flex; flex-direction: column; gap: 6px; align-items: flex-start; }
    .box p { margin: 0; }
    vv-value-text { align-self: stretch; }
  `,
})
export class PerRootEditor {
  readonly row = input.required<RootRow>();
  private readonly page = inject(RootPageStore);
  protected readonly copy = es.rootPage.properties;
  protected readonly anchor = `vv-perroot-${(menus += 1)}`;
  protected readonly help = computed(() => this.row().template?.help ?? '');
  /** The roots a relationship joins, which each have their box before she says anything. */
  private readonly joined = computed(() => joinedBy(this.page.data()?.properties ?? [])?.values[0]?.words ?? []);
  private readonly picked = computed(() => latest(this.page.rootId(), this.row().property, this.page.nodes()));
  protected readonly boxes = computed(() => {
    const said = this.picked().map((one) => ({ of: one.now.value.of ?? '', words: one.now.value.words.join('\n'), since: one.now.value.since, index: one.now.index as number | null }));
    const waiting = this.joined().filter((of) => !said.some((box) => box.of === of)).map((of) => ({ of, words: '', since: null, index: null }));
    return [...said, ...waiting].map((box) => ({ ...box, name: this.nameOf(box.of) }));
  });
  protected readonly candidates = computed(() => {
    const taken = new Set(this.boxes().map((box) => box.of));
    return this.page.catalogue().filter((root) => root.id !== this.page.rootId() && !root.deprecated)
      .map((root) => ({ of: referenceTo(this.page.rootId(), root.id), name: root.name }))
      .filter((one) => !taken.has(one.of));
  });

  private nameOf(of: string): string {
    const id = resolvePath(this.page.rootId(), of);
    return this.page.catalogue().find((root) => root.id === id)?.name ?? of;
  }

  protected write(box: { of: string; since: string | null; index: number | null }, words: string): void {
    const saved = box.index === null ? undefined : this.row().property.values[box.index];
    void this.page.put(this.row(), saved ? { ...saved, words: [words] } : this.page.value({ of: box.of, words: [words] }));
  }

  protected since(index: number, since: string | null): void {
    void this.page.moveValue(this.row(), index, since);
  }

  protected add(event: Event): void {
    const of = (event as CustomEvent<{ value: string }>).detail.value;
    void this.page.put(this.row(), this.page.value({ of, words: [''] }), true);
  }
}
