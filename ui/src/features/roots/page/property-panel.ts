import { ChangeDetectionStrategy, Component, computed, effect, inject, signal, untracked } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { PropertyValueView } from '../../../engine/bindings';
import { type Kind, kindOf, resolvePath, words } from '../../../rules/properties';
import { changesFrom, earlierNote, latestFirst, takenSince, wordsOfPart } from '../../../rules/root-page';
import { RootPageStore, type RootRow } from '../../../state/root-page.store';
import { TemplateActions } from '../../../state/template-actions';
import { KnowsEditor } from './knows-editor';
import { PerRootEditor } from './per-root-editor';
import { SinceClash } from './since-clash';
import { ValueCard } from './value-card';

/** One value on the panel: where it is in the file (none while it is not written yet) and what it says. */
interface Card {
  readonly key: string;
  readonly index: number | null;
  readonly value: PropertyValueView;
}

/** A value moved to a branch that already has one: she says which stays. */
interface Clash {
  readonly card: Card;
  readonly since: string | null;
  readonly now: string;
  readonly where: string;
}

/** The detail of one property, on the right where the connections were (P6). */
@Component({
  selector: 'vv-property-panel',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton, KnowsEditor, PerRootEditor, SinceClash, ValueCard],
  templateUrl: './property-panel.html',
  styleUrl: './property-panel.css',
  host: { '(keydown.escape)': 'close()' },
})
export class PropertyPanel {
  protected readonly page = inject(RootPageStore);
  protected readonly actions = inject(TemplateActions);
  protected readonly copy = es.rootPage.properties;
  protected readonly editLabel = computed(() => fill(this.copy.editTemplate, { template: this.page.template()?.title ?? '' }));
  protected readonly since = es.rootPage.since;
  protected readonly row = computed(() => this.page.selectedRow());
  private readonly name = computed(() => this.row()?.property.name ?? '');
  protected readonly kind = computed<Kind | null>(() => kindOf(this.row()?.property.holds ?? 'text'));
  protected readonly info = computed(() => es.rootPage.kinds[this.kind() ?? 'text']);
  protected readonly draft = signal<{ readonly since: string | null } | null>(null);
  protected readonly clash = signal<Clash | null>(null);
  private readonly forget = effect(() => {
    this.name();
    untracked(() => {
      this.draft.set(null);
      this.clash.set(null);
    });
  });
  protected readonly meta = computed(() => {
    const row = this.row();
    const template = this.page.template();
    const where = row?.template && template
      ? fill(this.copy.ofTemplate, { template: template.title })
      : fill(this.copy.onlyOfRoot, { name: this.page.shortName() });
    return `${this.info().label} · ${where}`;
  });
  /** The values, the latest first; a new one she is writing, and one to write on when there is none, stand above them. */
  protected readonly cards = computed<Card[]>(() => {
    const row = this.row();
    if (!row) return [];
    const ordered = this.ordered(row);
    const waiting = this.draft() ?? (ordered.length ? null : { since: null });
    const said = waiting && ordered.some((card) => card.value.since === waiting.since);
    return waiting && !said ? [{ key: waiting.since ?? '', index: null, value: this.page.value({ since: waiting.since }) }, ...ordered] : ordered;
  });
  protected readonly footnote = computed(() => {
    const row = this.row();
    return row ? earlierNote(this.page.rootId(), row.property, this.page.nodes()) : null;
  });
  protected readonly removeText = computed(() => fill(this.copy.removeFrom, { name: this.page.shortName() }));

  protected readonly toTemplate = computed(() => {
    const template = this.page.template();
    return template && !this.row()?.template ? fill(this.copy.addToTemplate, { template: template.title }) : null;
  });

  protected addToTemplate(): void {
    const row = this.row();
    if (row) void this.page.addToTemplate(row.property.name, row.property.holds);
  }

  private ordered(row: RootRow): Card[] {
    return latestFirst(this.page.rootId(), row.property, this.page.nodes()).map(({ value, index }) => ({ key: value.since ?? '', index, value }));
  }

  protected otherText(): string {
    return fill(this.since.chooseOther, wordsOfPart());
  }

  protected say(card: Card, said: string[]): void {
    const row = this.row();
    if (row) void this.page.put(row, { ...card.value, words: said });
  }

  protected saySoon(card: Card, said: string[]): void {
    const row = this.row();
    if (row) void this.page.put(row, { ...card.value, words: said }, true);
  }

  protected choose(card: Card, since: string | null): void {
    const row = this.row();
    if (!row || since === card.value.since) return;
    const other = takenSince(row.property, card.index, since);
    if (other) {
      const where = this.page.nodes().find((node) => node.id === resolvePath(this.page.rootId(), since ?? ''))?.code ?? this.since.always;
      this.clash.set({ card, since, now: words(other), where });
      return;
    }
    this.move(card, since);
  }

  private move(card: Card, since: string | null): void {
    const row = this.row();
    if (!row) return;
    if (card.index === null) this.draft.set({ since });
    else void this.page.moveValue(row, card.index, since);
  }

  protected clashTitle(clash: Clash): string {
    return fill(this.since.alreadyTitle, { property: this.name(), where: clash.where });
  }

  protected clashNow(clash: Clash): string {
    return fill(this.since.alreadyNow, { value: clash.now });
  }

  protected carryOn(clash: Clash, changeThat: boolean): void {
    this.clash.set(null);
    if (!changeThat) return;
    if (clash.card.index === null) this.draft.set(null);
    else this.move(clash.card, clash.since);
  }

  /** «Cambia en otro momento»: a new value, from the latest part of the work, to write. */
  protected changes(): void {
    const row = this.row();
    this.draft.set({ since: row ? changesFrom(this.page.rootId(), row.property, this.page.nodes()) : null });
  }

  protected close(): void {
    this.page.select(null);
  }

  protected remove(): void {
    void this.page.remove(this.name());
  }
}
