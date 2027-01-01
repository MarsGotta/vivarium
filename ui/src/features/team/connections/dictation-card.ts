import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { KiButton, KiCard, KiIcon, KiProgress, KiStatus } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import { megabytes, percentOf, progressOf, sizeOf } from '../../../rules/language/dictation';
import { DictationStore } from '../../../state/language/dictation.store';

/**
 * The third card of the connections, as EstadosConexiones.dc.html and ConexionesVacia.dc.html draw it:
 * the local dictation model, with its size stated before anything is downloaded.
 */
@Component({
  selector: 'vv-dictation-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiCard, KiIcon, KiProgress, KiStatus],
  templateUrl: './dictation-card.html',
  styleUrl: './dictation-card.css',
})
export class DictationCard {
  protected readonly dictation = inject(DictationStore);
  protected readonly copy = es.dictation;
  protected readonly percent = percentOf;
  protected readonly progress = progressOf;
  protected offer(total: number): string {
    return fill(this.copy.offer, { size: sizeOf(total) });
  }
  protected interrupted(received: number, total: number): string {
    return fill(this.copy.interrupted, { received: megabytes(received), total: sizeOf(total) });
  }
  protected readonly attribution = fill(es.dictation.attribution, es.dictation.attributionUrls);
  protected ready(total: number): string {
    return fill(this.copy.readyNote, { size: sizeOf(total) });
  }
}
