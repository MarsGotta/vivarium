import { ChangeDetectionStrategy, Component, computed, inject, input, linkedSignal, output, signal } from '@angular/core';
import { KiButton, KiCheckbox, KiIcon } from '@kimen/angular';
import { addToRoot as copy } from '../../copy/add-to-root';
import { fill } from '../../copy/es';
import { Focus } from './focus';
import type { AdditionOptions, RootType } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { isName } from '../../rules/add-to-root';
import type { OpenAddition } from '../../state/add-to-root.store';
import { Waits } from '../../shared/waits';
import type { Added } from './added';

/** A new root from the words: its name, what it is and whether the words become another of its names. */
@Component({
  selector: 'vv-new-step',
  host: { '(keydown)': 'key($event)' },
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [Focus, KiButton, KiCheckbox, KiIcon, Waits],
  templateUrl: './new-root.html',
  styleUrl: './new-root.css',
})
export class NewStep {
  readonly request = input.required<OpenAddition>();
  readonly options = input.required<AdditionOptions>();
  readonly types = input.required<readonly RootType[]>();
  readonly workId = input.required<string>();
  readonly typed = input('');
  readonly added = output<Added>();
  private readonly engine = inject(Engine);
  protected readonly copy = copy;

  protected readonly name = linkedSignal(() => this.typed());
  protected readonly kinds = computed(() => this.types().filter((type) => !type.unlisted));
  protected readonly kind = linkedSignal(() => this.kinds()[0]?.id ?? '');
  protected readonly words = computed(() => this.request().source.words);
  /** Only a short name that is not the root's own can become another of them. */
  protected readonly offersAlias = computed(() => isName(this.words(), Boolean(this.request().source.blockId)) && this.words().toLocaleLowerCase('es') !== this.name().trim().toLocaleLowerCase('es'));
  protected readonly alias = signal(true);
  protected readonly recognise = computed(() => fill(copy.recognise, { words: this.words() }));
  protected readonly recogniseHelp = computed(() => {
    const count = this.options().occurrences;
    return fill(copy.recogniseHelp, { count: count === 1 ? copy.times.one : fill(copy.times.many, { count: String(count) }) });
  });
  protected readonly born = computed(() => {
    const { source, draft } = this.options();
    return source ? fill(draft ? copy.bornDraft : copy.bornFirm, { label: source }) : '';
  });
  protected readonly busy = signal(false);
  protected readonly failed = signal(false);

  protected read(event: Event): void {
    this.name.set((event.target as HTMLInputElement).value);
  }

  protected tick(event: Event): void {
    this.alias.set((event.target as HTMLInputElement).checked);
  }

  protected async make(open: boolean): Promise<void> {
    const name = this.name().trim();
    if (!name || this.busy()) return;
    this.busy.set(true);
    this.failed.set(false);
    try {
      const outcome = await this.engine.createAdditionRoot(this.workId(), {
        source: this.request().source, name, typeId: this.kind(), alias: this.offersAlias() && this.alias(),
      });
      if (outcome.kind === 'added') this.added.emit({ outcome, open });
    } catch {
      this.failed.set(true);
    } finally {
      this.busy.set(false);
    }
  }

  protected key(event: KeyboardEvent): void {
    if (event.key !== 'Enter' || (event.target as HTMLElement).closest('ki-button, .vv-chip')) return;
    event.preventDefault();
    void this.make(event.metaKey);
  }
}
