import { ChangeDetectionStrategy, Component, booleanAttribute, computed, inject, input } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { discoveries as copy } from '../../copy/discoveries';
import type { EarlyName } from '../../rules/story/discoveries';
import { FoundStore } from '../../state/story/found.store';
import { WorkStore } from '../../state/writing/work.store';
import { EditorSessionStore } from '../../state/writing/editor-session.store';

/**
 * «… sale en 1.2 y no se explica hasta 2.2.», wherever it is said: in Métricas, in Dónde estamos and on reviewing the part where it
 * is named. Counted from names and aliases, without AI. «Está bien así» sets it aside in all of them, and in Descubrimientos.
 */
@Component({
  selector: 'vv-named-early',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  template: `
    @for (line of lines(); track line.look.key) {
      <div class="line">
        <span><b>{{ line.name }}</b>{{ line.rest }}</span>
        <span class="ways">
          <ki-button variant="quaternary" size="xs" (click)="see(line)">{{ copy.see }}</ki-button>
          <ki-button variant="quaternary" size="xs" (click)="fine(line)">{{ copy.fine }}</ki-button>
        </span>
      </div>
    }
  `,
  styles: `
    :host { display: block; }
    :host(:empty) { display: none; }
    .line { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 8px; padding: 10px 14px; font-size: 13px; line-height: 20px; border-bottom: 1px solid var(--vv-line); }
    b { font-weight: 600; }
    .ways { display: flex; gap: 4px; }
  `,
})
export class NamedEarly {
  /** On reviewing: only what is named in the open part. */
  readonly here = input(false, { transform: booleanAttribute });
  private readonly found = inject(FoundStore);
  private readonly work = inject(WorkStore);
  private readonly session = inject(EditorSessionStore);
  protected readonly copy = copy;
  protected readonly lines = computed(() => {
    const only = this.here() ? (this.session.current()?.id ?? '') : null;
    return this.found.early().filter((line) => only === null || line.part === only);
  });

  constructor() {
    this.found.reload();
  }

  protected see(line: EarlyName): void {
    void this.work.openBranch(line.part);
  }

  protected fine(line: EarlyName): Promise<void> {
    return this.found.fine(line.look);
  }
}
