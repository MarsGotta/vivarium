import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiAlert, KiButton } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import { DraftStore } from '../../../state/writing/draft.store';

/** What the editor says when Claude stops a draft at its usage limit: EstadosEditor's «Límite de uso al pedir un borrador». */
@Component({
  selector: 'vv-draft-limit',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiAlert, KiButton],
  templateUrl: './draft-limit.html',
  styleUrl: './draft-limit.css',
})
export class DraftLimit {
  protected readonly drafts = inject(DraftStore);
  protected readonly copy = es.drafts;
  protected readonly heading = computed(() => fill(this.copy.limit, { model: es.settings.modelNames[this.drafts.model()] }));
}
