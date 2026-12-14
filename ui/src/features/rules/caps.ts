import { ChangeDetectionStrategy, Component, input, computed, inject, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { RulesStore } from '../../state/rules.store';
import { SpaceStore } from '../../state/space.store';

/** «Topes y dialecto»: the author's caps, shared and per work, as the lines of the Markdown file they live in. */
@Component({
  selector: 'vv-caps',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  templateUrl: './caps.html',
  styleUrl: './rules.css',
  host: { '[class.vv-window]': '!framed()', '[class.framed]': 'framed()', '(keydown.escape)': 'rules.hide()' },
})
export class CapsScreen {
  /** Whether it stands in the centre of the workspace, with the lateral and the bar of the work. */
  readonly framed = input(false);
  protected readonly rules = inject(RulesStore);
  private readonly space = inject(SpaceStore);
  protected readonly copy = es.caps;
  protected readonly common = es.rules;
  protected readonly author = computed(() => {
    const status = this.space.status();
    return status?.kind === 'space' ? status.folder : '';
  });
  /** What the author typed in each scope and the file does not hold yet; `''` is the shared scope. */
  protected readonly drafts = signal<Readonly<Record<string, string>>>({});
  protected readonly saved = signal<string | null>(null);

  protected text(scope: string, held: string): string {
    return this.drafts()[scope] ?? held;
  }

  protected type(scope: string, event: Event): void {
    if (event.target instanceof HTMLTextAreaElement) {
      const value = event.target.value;
      this.drafts.update((all) => ({ ...all, [scope]: value }));
      this.saved.set(null);
    }
  }

  protected label(scope: string): string {
    return fill(this.copy.field, { scope });
  }

  protected dialect(name: string | null): string {
    return name ? fill(this.copy.dialect, { dialect: name }) : this.copy.noDialect;
  }

  protected refusal(): string | null {
    const detail = this.rules.refusal();
    return detail === null ? null : fill(this.copy.invalid, { detail });
  }

  protected async save(scope: string, workId: string | null, held: string): Promise<void> {
    if (await this.rules.saveCaps(workId, this.text(scope, held))) {
      this.drafts.update((all) => Object.fromEntries(Object.entries(all).filter(([key]) => key !== scope)));
      this.saved.set(scope);
    }
  }
}
