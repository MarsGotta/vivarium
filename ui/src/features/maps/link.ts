import { ChangeDetectionStrategy, Component, computed, input, output, signal } from '@angular/core';
import { KiButton, KiInput, KiOption, KiSelect } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { RootSummary, RootType } from '../../engine/bindings';
import { Waits } from '../../shared/waits';

/** What the author decided about a new line: where it starts, where it goes, its words, and whether it is a relationship. */
export interface NewLink {
  readonly owner: string;
  readonly to: string;
  readonly label: string;
  readonly relation: boolean;
}

/**
 * The small panel that asks for the words of a new line between two roots, with the words the kind of root usually
 * takes. A line between a character and another root starts at the other root; between two characters it can also be a
 * relationship, a root of its own with an empty text ready to write.
 */
@Component({
  selector: 'vv-map-link',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiInput, KiOption, KiSelect, Waits],
  templateUrl: './link.html',
  styleUrl: './link.css',
})
export class MapLink {
  readonly from = input.required<RootSummary>();
  /** The root the line goes to; without one, the panel asks for it. */
  readonly to = input<RootSummary | null>(null);
  readonly candidates = input.required<readonly RootSummary[]>();
  readonly types = input.required<readonly RootType[]>();
  readonly busy = input(false);
  readonly failed = input(false);
  readonly saved = output<NewLink>();
  readonly cancelled = output<void>();
  protected readonly copy = es.maps.linking;
  protected readonly label = signal('');
  private readonly picked = signal<string | null>(null);

  protected readonly target = computed(() => this.to() ?? this.candidates().find((root) => root.id === this.picked()) ?? null);
  protected readonly choices = computed(() => this.candidates().filter((root) => root.id !== this.from().id));
  protected readonly title = computed(() => {
    const target = this.target();
    return target
      ? fill(this.copy.title, { from: this.from().name, to: target.name })
      : fill(this.copy.titleOpen, { from: this.from().name });
  });
  private person(root: RootSummary | null): boolean {
    return Boolean(root && this.types().find((kind) => kind.id === root.typeId)?.relationMember);
  }

  /** Two characters can be joined by a relationship. */
  protected readonly between = computed(() => this.person(this.from()) && this.person(this.target()));
  /** A line between a character and another root starts at the other root, where its words make sense. */
  private readonly owner = computed(() => {
    const [from, target] = [this.from(), this.target()];
    return target && this.person(from) && !this.person(target) ? target : from;
  });
  protected readonly suggestions = computed(() => {
    const [owner, target] = [this.owner(), this.target()];
    const other = owner === target ? this.from() : target;
    if (!other || !this.person(other)) return [];
    return this.types().find((kind) => kind.id === owner.typeId)?.linkLabels ?? [];
  });

  protected typed(event: Event): void {
    const field = event.target;
    if (field instanceof HTMLElement && 'value' in field && typeof field.value === 'string') this.label.set(field.value);
  }

  protected pick(event: Event): void {
    this.picked.set((event.currentTarget as HTMLSelectElement).value || null);
  }

  protected use(label: string): void {
    this.label.set(label);
  }

  protected save(relation: boolean): void {
    const [target, owner] = [this.target(), this.owner()];
    if (!target || this.busy()) return;
    const other = owner === target ? this.from() : target;
    this.saved.emit({ owner: owner.id, to: other.id, label: this.label().trim(), relation });
  }
}
