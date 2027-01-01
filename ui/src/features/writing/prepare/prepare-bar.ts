import { ChangeDetectionStrategy, Component, computed, effect, inject, signal, untracked } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es } from '../../../copy/es';
import { partNames, preparationLine } from '../../../rules/documents/preparation';
import { PreparationStore } from '../../../state/writing/preparation.store';
import { RootCatalogueStore } from '../../../state/roots/root-catalogue.store';
import { EditorSessionStore } from '../../../state/writing/editor-session.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { PreparePanel } from './prepare-panel';

/**
 * The card above the text, as Main.dc.html draws it: folded to one line made of its three parts (what the plan asks of this
 * part, who comes out and what to practise), and unfolding on a click to those three, short, with the text still below.
 * It is the only place Preparar lives.
 */
@Component({
  selector: 'vv-prepare-bar',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, PreparePanel],
  template: `
    <button type="button" class="prepare-bar" [attr.aria-expanded]="open()" (click)="open.set(!open())">
      <ki-icon name="book-open" aria-hidden="true" />
      <strong>{{ copy.title }}</strong>
      <span class="summary">{{ open() ? '' : summary() }}</span>
      <ki-icon class="chevron" [name]="open() ? 'chevron-up' : 'chevron-down'" aria-hidden="true" />
    </button>
    @if (open()) {
      <div class="unfolded"><vv-prepare-panel /></div>
    }
  `,
  styleUrl: './prepare-bar.css',
})
export class PrepareBar {
  private readonly preparation = inject(PreparationStore);
  private readonly context = this.preparation.context;
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly rootList = inject(RootCatalogueStore);
  protected readonly copy = es.prepare;
  protected readonly open = signal(false);

  constructor() {
    // «Preparar la parte» in «Dónde estamos» opens the part with the card unfolded, once.
    effect(() => {
      const asked = this.preparation.unfoldFor();
      if (!asked || asked !== this.session.current()?.id) return;
      untracked(() => {
        this.open.set(true);
        this.preparation.unfoldFor.set(null);
      });
    });
  }

  private readonly catalogue = computed(() => this.rootList.catalogue.hasValue() ? this.rootList.catalogue.value() : undefined);

  /** The folded line, of the part that is open. */
  protected readonly summary = computed(() => {
    const names = partNames(this.openWork.work()?.nodes ?? [], this.session.current()?.id);
    return preparationLine(this.context(), { names, catalogue: this.catalogue(), plans: this.openWork.plans() });
  });
}
