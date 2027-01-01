import { ChangeDetectionStrategy, Component, computed, inject, input, output, resource, signal } from '@angular/core';
import { KiButton, KiOption, KiSelect } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { LinkRepairText } from '../../../engine/bindings';
import { Engine } from '../../../engine/engine.service';
import { Waits } from '../../../shared/waits';
import { type LinkRepairChoice, RootLinksStore } from '../../../state/roots/root-links.store';

/**
 * «Arreglar» on a root whose link leads to a file that is not there: the author picks the root the link should lead to, sees the
 * exact text that would be written in its place, and only then is the root rewritten (through the engine's store). It never
 * writes before that second button.
 */
@Component({
  selector: 'vv-link-repair',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiOption, KiSelect, Waits],
  template: `
    <div class="repair" role="group" [attr.aria-label]="copy.to">
      <ki-select [label]="copy.to" size="sm" [value]="chosen() ?? ''" [disabled]="busy()" (change)="pick($event)">
        <ki-option value="">{{ copy.pick }}</ki-option>
        @for (root of roots(); track root.id) {
          <ki-option [value]="root.id">{{ root.name }}</ki-option>
        }
      </ki-select>
      @if (preview(); as changes) {
        <ul class="exact" [attr.aria-label]="copy.exact">
          @for (change of changes; track $index) {
            <li>{{ line(change) }}</li>
          }
        </ul>
        <div class="actions">
          <ki-button variant="quaternary" size="xs" [waits]="busy()" (click)="cancelled.emit()">{{ copy.leave }}</ki-button>
          <ki-button variant="secondary" size="xs" [waits]="busy()" (click)="apply()">{{ copy.apply }}</ki-button>
        </div>
      }
      @if (failed()) {
        <span class="vv-meta" role="status">{{ copy.failed }}</span>
        @if (chosen() && !preview()) {
          <ki-button variant="quaternary" size="xs" [waits]="busy()" (click)="load(chosen())">{{ copy.retry }}</ki-button>
        }
      }
    </div>
  `,
  styles: `
    :host { display: block; }
    .repair { display: flex; flex-direction: column; gap: var(--vv-s2); margin-top: 6px; }
    .exact { margin: 0; padding-left: 16px; font-size: 12px; line-height: 17px; overflow-wrap: anywhere; }
    .actions { display: flex; justify-content: flex-end; gap: var(--vv-s2); }
  `,
})
export class LinkRepair {
  private readonly engine = inject(Engine);
  private readonly links = inject(RootLinksStore);
  readonly workId = input.required<string>();
  /** The root whose link leads nowhere. */
  readonly rootId = input.required<string>();
  /** The destination as the root writes it. */
  readonly target = input.required<string>();
  readonly repaired = output<void>();
  readonly cancelled = output<void>();
  protected readonly copy = es.health.repairLink;
  protected readonly chosen = signal<string | null>(null);
  protected readonly preview = signal<LinkRepairText[] | null>(null);
  protected readonly busy = signal(false);
  protected readonly failed = signal(false);
  private readonly catalogue = resource({
    params: () => this.workId(),
    loader: ({ params }) => this.engine.listRoots(params),
  });
  /** The roots the link may lead to: any but the one that holds it, as the map's own picker offers them. */
  protected readonly roots = computed(() =>
    (this.catalogue.hasValue() ? this.catalogue.value().roots : []).filter((root) => root.id !== this.rootId() && !root.malformed && !root.deprecated),
  );

  protected line(change: LinkRepairText): string {
    return fill(this.copy.change, { before: change.before, after: change.after });
  }

  private choice(newRoot: string): LinkRepairChoice {
    return { owner: this.rootId(), broken: this.target(), newRoot };
  }

  /** The root picked: what would be written is shown, and nothing is written yet. */
  protected async pick(event: Event): Promise<void> {
    const id = (event.currentTarget as HTMLSelectElement).value || null;
    this.chosen.set(id);
    await this.load(id);
  }

  /** Reads again what would be written for the root chosen: also what a failed reading is retried with. */
  protected async load(id: string | null): Promise<void> {
    this.preview.set(null);
    this.failed.set(false);
    if (!id) return;
    this.busy.set(true);
    try {
      this.preview.set(await this.links.preview(this.workId(), this.choice(id)));
    } catch {
      this.failed.set(true);
    } finally {
      this.busy.set(false);
    }
  }

  protected async apply(): Promise<void> {
    const id = this.chosen();
    if (!id || this.busy()) return;
    this.failed.set(false);
    this.busy.set(true);
    try {
      if (!(await this.links.repair(this.workId(), this.choice(id)))) return this.failed.set(true);
      this.repaired.emit();
    } catch {
      this.failed.set(true);
    } finally {
      this.busy.set(false);
    }
  }
}
