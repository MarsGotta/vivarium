import { ChangeDetectionStrategy, Component, computed, effect, inject, signal, untracked } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { RootValue } from '../../engine/bindings';
import { RootKept } from './root-kept';
import { RootStore } from '../../state/root.store';
import { RootDraftFields } from './root-draft-fields';
import { RootFieldValue } from './root-field-value';
import { RootProposals } from './root-proposals';

/** The OKF list of where a root comes from: the page says it once, under «Fuente» in its column, never as a row of the card. */
const SOURCES = 'sources';

/** Which row of the card a field is: the kit's field by its key, and each of the author's own fields by its place too. */
function rowKey(row: RootValue): string {
  return `${row.field.key}:${row.own ?? ''}`;
}

/**
 * The fields of a root, filled first (PropPersonaje): what the root already says, the author's own fields after the kit's, then the
 * chip «Añadir un campo» for the rest, a secret's empty lists of who knows it among them. A field the author has opened or the AI
 * has proposed something for stays in view.
 */
@Component({
  selector: 'vv-root-fields',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, RootDraftFields, RootFieldValue, RootKept, RootProposals],
  templateUrl: './root-fields.html',
  styleUrl: './root-fields.css',
})
export class RootFields {
  protected readonly roots = inject(RootStore);
  protected readonly copy = es.roots;
  protected readonly menu = signal(false);
  private readonly opened = signal<ReadonlySet<string>>(new Set());
  private readonly proposed = computed(() => {
    const found = this.roots.proposals.hasValue() ? this.roots.proposals.value() : undefined;
    return new Set((found?.chat ?? []).map((item) => item.proposal.field).filter((field): field is string => field !== null));
  });
  private readonly rootId = computed(() => this.roots.view()?.summary.id);
  private readonly all = computed(() => (this.roots.view()?.fields ?? []).filter((row) => row.field.key !== SOURCES));
  private readonly keptUnder = computed(() => new Set((this.roots.kept.hasValue() ? this.roots.kept.value() : []).map((fact) => fact.heading)));
  private readonly filled = (row: RootValue): boolean => row.values.length > 0 || row.records.length > 0 || this.keptUnder().has(row.field.label);
  protected readonly shown = computed(() => this.all().filter((row) => this.filled(row)
    || this.opened().has(rowKey(row)) || (row.own === null && (this.proposed().has(row.field.key) || this.roots.changed(row.field.key)))));
  protected readonly hidden = computed(() => this.all().filter((row) => row.editable && !this.shown().includes(row)));

  constructor() {
    // Another root opened: what was opened in the last one is forgotten.
    effect(() => {
      this.rootId();
      untracked(() => {
        this.opened.set(new Set());
        this.menu.set(false);
      });
    });
  }

  protected reveal(row: RootValue): void {
    this.opened.set(new Set([...this.opened(), rowKey(row)]));
    this.menu.set(false);
    if (row.field.structured) this.roots.openRecord(row.field.key, row.records.length);
  }

  protected addLabel(field: string): string {
    return fill(this.copy.addRecord, { field });
  }
}
