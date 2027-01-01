import { Injectable, inject } from '@angular/core';
import type { VoicePlace } from '../../engine/bindings';
import { AuthorPages } from '../../state/shell/author-pages';
import { VoiceStore } from '../../state/voice/voice.store';
import { WorkStore } from '../../state/writing/work.store';
import { VisitStore } from '../../state/writing/visit.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';

/** «Ir a la frase»: leaves Tu voz for the part a passage was taken from, at its words. */
@Injectable({ providedIn: 'root' })
export class GoToSentence {
  private readonly voice = inject(VoiceStore);
  private readonly work = inject(WorkStore);
  private readonly visit = inject(VisitStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly pages = inject(AuthorPages);

  async go(place: VoicePlace, quote: string): Promise<void> {
    this.voice.keepPlace();
    await this.voice.settle();
    if (!await this.pages.closeAll()) return;
    const open = this.openWork.id();
    if (open !== place.workId) {
      if (open) await this.visit.closeWork();
      await this.visit.openWork(place.workId);
    }
    await this.work.openBranchAtQuote(place.branchId, place.moved ? null : quote, false, () => undefined);
  }
}
