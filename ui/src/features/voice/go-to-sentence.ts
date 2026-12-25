import { Injectable, inject } from '@angular/core';
import type { VoicePlace } from '../../engine/bindings';
import { AuthorPages } from '../../state/author-pages';
import { VoiceStore } from '../../state/voice.store';
import { WorkStore } from '../../state/work.store';

/** «Ir a la frase»: leaves Tu voz for the part a passage was taken from, at its words. */
@Injectable({ providedIn: 'root' })
export class GoToSentence {
  private readonly voice = inject(VoiceStore);
  private readonly work = inject(WorkStore);
  private readonly pages = inject(AuthorPages);

  async go(place: VoicePlace, quote: string): Promise<void> {
    this.voice.keepPlace();
    await this.voice.settle();
    if (!await this.pages.closeAll()) return;
    const open = this.work.work()?.id;
    if (open !== place.workId) {
      if (open) await this.work.closeWork();
      await this.work.openWork(place.workId);
    }
    await this.work.openBranchAtQuote(place.branchId, place.moved ? null : quote, false, () => undefined);
  }
}
