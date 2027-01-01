import { ChangeDetectionStrategy, Component, computed, effect, inject, input, signal, untracked } from '@angular/core';
import { KiButton, KiIcon, KiIconButton, KiInput, KiOption, KiSelect } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import {
  CAP_KINDS,
  type CapEntry,
  type CapKind,
  DIALECTS,
  type Dialect,
  add,
  change,
  dialectOf,
  isComplete,
  parseEntries,
  remove,
  textOf,
  withDialect,
} from '../../../rules/voice/caps-lines';
import { RulesStore } from '../../../state/voice/rules.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';

/**
 * One scope of the caps, as rows: a kind, its value and a way to take it away, and the dialect as a choice. What she does is
 * saved as soon as a row is complete; the lines of the file she did not touch keep their bytes (rules/caps-lines).
 */
@Component({
  selector: 'vv-caps-scope',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton, KiInput, KiOption, KiSelect],
  templateUrl: './caps-scope.html',
  styleUrl: './caps-scope.css',
})
export class CapsScope {
  readonly title = input.required<string>();
  readonly hint = input<string | null>(null);
  /** The work this scope belongs to; null for the caps of every work. */
  readonly workId = input<string | null>(null);
  /** The text of the scope as the engine holds it. */
  readonly held = input.required<string>();
  /** The lines of the scope the engine does not read, so none of them is applied. */
  readonly unread = input.required<readonly string[]>();
  protected readonly rules = inject(RulesStore);
  protected readonly copy = es.caps;
  protected readonly kinds = CAP_KINDS;
  protected readonly dialects = DIALECTS;
  protected readonly talks = inject(OpenWorkStore).talks;
  protected readonly entries = signal<readonly CapEntry[]>([]);
  protected readonly rows = computed(() => this.entries().filter((entry): entry is CapEntry & { kind: CapKind } => entry.kind !== 'other' && entry.kind !== 'dialect'));
  protected readonly dialect = computed(() => dialectOf(this.entries()));
  protected readonly saved = signal(false);
  protected readonly heading = computed(() => fill(this.copy.scopeLimits, { scope: this.title() }));
  /** The text this scope last wrote: what comes back in `held` is hers, and must not take the rows she is typing back from her. */
  private written: string | null = null;

  constructor() {
    // What the file holds now: taken as the rows unless it is already what the rows say (her own save coming back).
    effect(() => {
      const held = this.held();
      untracked(() => {
        if (held.trim() === this.written) return;
        this.written = null;
        if (held.trim() !== textOf(this.entries())) this.entries.set(parseEntries(held));
      });
    });
  }

  protected kindLabel(kind: CapKind): string {
    return this.copy.kinds[kind];
  }

  protected labels(kind: CapKind): readonly [string, string] {
    return this.copy.fields[kind];
  }

  protected dialectLabel(dialect: Dialect): string {
    return this.copy.dialects2[dialect];
  }

  protected incomplete(entry: CapEntry): boolean {
    return entry.raw === null && !isComplete(entry) && (entry.a.trim() !== '' || entry.b.trim() !== '');
  }

  protected chooseKind(entry: CapEntry, event: Event): void {
    const kind = (event.target as HTMLSelectElement).value as CapKind;
    if (CAP_KINDS.includes(kind)) this.update(change(this.entries(), entry.id, { kind, a: '', b: '' }));
  }

  protected type(entry: CapEntry, field: 'a' | 'b', event: Event): void {
    this.entries.set(change(this.entries(), entry.id, { [field]: (event.target as HTMLInputElement).value }));
  }

  /** The author is done with a field (she left it or pressed Enter): the row is saved when it is complete. */
  protected commit(): void {
    this.update(this.entries());
  }

  protected chooseDialect(event: Event): void {
    const word = (event.target as HTMLSelectElement).value as Dialect;
    if (DIALECTS.includes(word)) this.update(withDialect(this.entries(), word));
  }

  protected addRow(): void {
    this.entries.set(add(this.entries(), 'forbidden'));
  }

  protected drop(entry: CapEntry): void {
    this.update(remove(this.entries(), entry.id));
  }

  private update(next: readonly CapEntry[]): void {
    this.entries.set(next);
    void this.flush();
  }

  /** Writes the scope while what the rows say is not what the file holds, one save at a time. */
  private async flush(): Promise<void> {
    // `held` is a signal input that only changes once change detection has run, so what was just written is remembered here.
    while (textOf(this.entries()) !== (this.written ?? this.held().trim())) {
      const text = textOf(this.entries());
      if (this.rules.busy()) {
        await new Promise((resolve) => setTimeout(resolve, 120));
        continue;
      }
      if (!(await this.rules.saveCaps(this.workId(), text))) return;
      this.written = text;
      this.saved.set(true);
    }
  }
}
