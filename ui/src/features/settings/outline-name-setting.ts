import { ChangeDetectionStrategy, Component, computed, inject, input, linkedSignal, resource, signal } from '@angular/core';
import { KiButton, KiInput } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { Engine } from '../../engine/engine.service';
import { OutlineViewsStore } from '../../state/documents/outline-views.store';
import { Waits } from '../../shared/waits';

/**
 * «Nombre de la escaleta», in Ajustes de la obra (P19, DocEscaletaEspecies: «El escritor puede renombrarla en Ajustes de la
 * obra»): what the work calls its outline, «Escaleta», «Temario», «Índice» or her own word. It is kept in the work's own
 * settings file through the engine's store; an empty name gives back the kit's. The main window names it so at once.
 */
@Component({
  selector: 'vv-outline-name-setting',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiInput, Waits],
  template: `
    @if (naming.value(); as naming) {
      <div class="outline-name">
        <ki-input class="field" size="sm" [attr.label]="copy.nameLabel" [label]="copy.nameLabel" [value]="draft()" [placeholder]="naming.kitName"
          (input)="typed($event)" (keydown.enter)="save()" />
        <ki-button variant="secondary" size="sm" [disabled]="!changed()" [waits]="busy()" (click)="save()">{{ copy.nameSave }}</ki-button>
        <span class="vv-meta wide">{{ hint() }}</span>
        @if (failed()) {
          <span class="vv-meta wide" role="status">{{ copy.nameFailed }}</span>
        }
      </div>
    }
  `,
  styles: `
    :host { display: block; }
    .outline-name { display: flex; flex-wrap: wrap; align-items: flex-end; gap: 8px 10px; }
    .field { flex: 1 1 240px; }
    .wide { flex-basis: 100%; }
  `,
})
export class OutlineNameSetting {
  /** The work whose outline is named. */
  readonly workId = input<string | null>(null);
  private readonly engine = inject(Engine);
  private readonly outlines = inject(OutlineViewsStore);
  protected readonly copy = es.outlineViews;
  protected readonly busy = signal(false);
  protected readonly failed = signal(false);
  private readonly saved = signal(0);
  protected readonly naming = resource({
    params: () => ({ work: this.workId(), saved: this.saved() }),
    loader: ({ params }) => (params.work ? this.engine.outlineNaming(params.work) : Promise.resolve(null)),
  });
  /** What the field holds: the work's name for its outline, as the author types over it. */
  protected readonly draft = linkedSignal(() => this.naming.value()?.name ?? '');
  protected readonly changed = computed(() => this.draft().trim() !== (this.naming.value()?.name ?? ''));
  protected readonly hint = computed(() => fill(this.copy.nameHint, { kit: this.naming.value()?.kitName ?? '' }));

  protected typed(event: Event): void {
    this.draft.set((event.target as HTMLInputElement).value);
  }

  protected async save(): Promise<void> {
    const work = this.workId();
    if (!work || this.busy() || !this.changed()) return;
    this.busy.set(true);
    this.failed.set(false);
    try {
      const name = this.draft().trim();
      await this.outlines.rename(work, name === '' ? null : name);
      this.saved.update((count) => count + 1);
    } catch {
      this.failed.set(true);
    } finally {
      this.busy.set(false);
    }
  }
}
