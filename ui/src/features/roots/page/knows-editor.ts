import { ChangeDetectionStrategy, Component, computed, inject, input, resource, signal } from '@angular/core';
import { KiButton, KiIcon, KiMenu, KiMenuItem, KiSegment, KiSegmentedControl } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { DiscoveryAhead } from '../../../engine/bindings';
import { Engine } from '../../../engine/engine.service';
import { latest, referenceTo, resolvePath } from '../../../rules/roots/properties';
import { RootPageStore, type RootRow } from '../../../state/roots/root-page.store';
import { RootCatalogueStore } from '../../../state/roots/root-catalogue.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { SinceMenu } from './since-menu';

const READER = 'reader';
const STATES = ['not-yet', 'suspects', 'knows'] as const;
let menus = 0;

/** «Quién lo sabe»: only the people she puts, each with what they know and since when. */
@Component({
  selector: 'vv-knows-editor',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiMenu, KiMenuItem, KiSegment, KiSegmentedControl, SinceMenu],
  template: `
    @for (person of people(); track person.who) {
      <div class="person">
        <p class="name">{{ person.name }}</p>
        <ki-segmented-control size="sm" [label]="person.name" [value]="person.state" (ki-change)="state(person.index, $event)">
          @for (one of states; track one) {
            <ki-segment [value]="one">{{ copy.states[one] }}</ki-segment>
          }
        </ki-segmented-control>
        @if (toCome(person.who); as words) {
          <p class="vv-meta to-come">{{ words }}</p>
        }
        <div class="foot">
          <vv-since-menu [since]="person.since" (chosen)="since(person.index, $event)" />
          <button type="button" class="vv-plain x" [attr.aria-label]="removeLabel(person.name)" (click)="remove(person.index)"><ki-icon name="x" /></button>
        </div>
        <ki-button variant="quaternary" size="xs" (click)="changed(person.who)">{{ words.change }}</ki-button>
      </div>
    }
    <ki-button [id]="anchor" variant="quaternary" size="sm"><ki-icon slot="start" name="plus" />{{ copy.someoneElse }}</ki-button>
    <ki-menu [anchor]="anchor" [label]="copy.someoneElse" (ki-select)="add($event)">
      @for (one of candidates(); track one.who) {
        <ki-menu-item [value]="one.who">{{ one.name }}</ki-menu-item>
      }
    </ki-menu>
  `,
  styles: `
    :host { display: flex; flex-direction: column; align-self: stretch; gap: 8px; align-items: flex-start; }
    .person { align-self: stretch; padding: 12px; border: 1px solid var(--vv-line); border-radius: 12px; background: var(--vv-raised); display: flex; flex-direction: column; gap: 8px; align-items: flex-start; }
    .name { margin: 0; font-size: calc(14px * var(--vv-text-scale, 1)); }
    .to-come { margin: 0; }
    .foot { display: flex; align-items: center; gap: 8px; }
    .person ki-segmented-control { align-self: stretch; white-space: nowrap; --ki-segmented-track-bg: var(--vv-sunk); --ki-segmented-selected-bg: var(--vv-raised); --ki-segmented-selected-fg: var(--vv-ink); --ki-segmented-selected-border-width: 0; --ki-segmented-selected-shadow: 0 1px 2px rgba(var(--vv-ink-rgb), 0.14); --ki-segment-font-size: calc(12px * var(--vv-text-scale, 1)); --ki-segment-padding-inline: 8px; }
    .x { border: 0; background: none; padding: 0; color: var(--vv-ink-3); cursor: pointer; }
  `,
})
export class KnowsEditor {
  readonly row = input.required<RootRow>();
  private readonly page = inject(RootPageStore);
  private readonly rootList = inject(RootCatalogueStore);
  protected readonly copy = es.rootPage.properties;
  protected readonly words = es.rootPage.since;
  protected readonly states = STATES;
  protected readonly anchor = `vv-knows-${(menus += 1)}`;
  private readonly pending = signal<string | null>(null);
  private readonly engine = inject(Engine);
  private readonly openWork = inject(OpenWorkStore);
  /** Read again each time the file moves on. */
  private readonly found = resource({
    params: () => {
      const work = this.openWork.id();
      return work ? { work, revision: this.page.data()?.revision } : undefined;
    },
    loader: ({ params }) => this.engine.discoveries(params.work),
  });
  protected readonly people = computed(() => latest(this.page.rootId(), this.row().property, this.page.nodes()).map((one) => {
    const value = one.now.value;
    return { who: value.who ?? '', name: this.nameOf(value.who ?? ''), state: value.words[0] ?? 'not-yet', since: value.since, index: one.now.index };
  }));
  private readonly members = computed(() => {
    const kinds = this.rootList.catalogue.hasValue() ? this.rootList.catalogue.value().types : [];
    return this.page.catalogue().filter((root) => root.id !== this.page.rootId() && !root.deprecated
      && kinds.find((kind) => kind.id === root.typeId)?.relationMember === true && !kinds.find((kind) => kind.id === root.typeId)?.relation);
  });
  protected readonly candidates = computed(() => {
    const taken = new Set(this.people().map((person) => person.who));
    return [...this.members().map((root) => ({ who: referenceTo(this.page.rootId(), root.id), name: root.name })), { who: READER, name: this.copy.reader }]
      .filter((one) => !taken.has(one.who));
  });

  private nameOf(who: string): string {
    if (who === READER) return this.copy.reader;
    const id = resolvePath(this.page.rootId(), who);
    return this.page.catalogue().find((root) => root.id === id)?.name ?? who;
  }

  protected removeLabel(name: string): string {
    return fill(this.copy.unlink, { name });
  }

  /** Where she means that one to find it out, as Descubrimientos has it: a part, or not decided yet. */
  protected toCome(who: string): string {
    const planned = this.plannedFor(who === READER ? READER : resolvePath(this.page.rootId(), who));
    if (!planned) return '';
    if (planned.at === null) return this.copy.undecided;
    const part = this.found.value()?.parts[planned.at];
    return planned.know === 'knows' && part ? fill(this.copy.learnsAt, { where: part.label }) : '';
  }

  private plannedFor(id: string | null): DiscoveryAhead | null {
    const secrets = this.found.hasValue() ? this.found.value().secrets : [];
    const claims = secrets.find((secret) => secret.id === this.page.rootId())?.claims ?? [];
    return claims.find((claim) => claim.who === id)?.planned ?? null;
  }

  private valueAt(index: number) {
    return this.row().property.values[index];
  }

  protected state(index: number, event: Event): void {
    const value = this.valueAt(index);
    const chosen = (event as CustomEvent<{ value: string }>).detail?.value;
    if (value && chosen && chosen !== value.words[0]) void this.page.put(this.row(), { ...value, words: [chosen] }, true);
  }

  protected since(index: number, since: string | null): void {
    void this.page.moveValue(this.row(), index, since);
  }

  protected remove(index: number): void {
    void this.page.removeValue(this.row().property.name, index);
  }

  /** What changes later for that person is said from the part that is open. */
  protected changed(who: string): void {
    this.pending.set(who);
    const current = this.people().find((person) => person.who === who);
    if (current) void this.page.put(this.row(), this.page.value({ who, words: [current.state], since: this.openSince() }), true);
  }

  private openSince(): string | null {
    const open = this.page.nodes().filter((node) => !node.container && !node.level.holdsPlan).at(-1);
    return open ? referenceTo(this.page.rootId(), open.id) : null;
  }

  protected add(event: Event): void {
    const who = (event as CustomEvent<{ value: string }>).detail.value;
    void this.page.put(this.row(), this.page.value({ who, words: ['not-yet'] }), true);
  }
}
