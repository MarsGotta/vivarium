import { Injectable, inject } from '@angular/core';
import { es } from '../../copy/es';
import type { Block } from '../../engine/bindings';
import { shownBlocks } from '../../rules/writing/blocks';
import { type LetGo, goingBack } from '../../rules/writing/held-paragraph';
import { type Notice, Notices } from '../base/notices.store';
import type { ViewParagraphs } from './paragraph-host';

/** What was let go, and the document of the view it was written in. */
export interface LetGoIn extends LetGo {
  document: string;
}

/**
 * What Esc lets go of a paragraph written in its place, while its notice offers it: «Deshacer» writes it back where the
 * paragraph is now, by the way every edit in place takes. Where that cannot be told, nothing is written, and the words
 * wait in a notice to be copied.
 */
@Injectable({ providedIn: 'root' })
export class LetGoParagraphs {
  private readonly notices = inject(Notices);

  /** Says that the paragraph stays as it was, with the way back. */
  offer(host: ViewParagraphs, gone: LetGoIn): Notice {
    return this.notices.say({ text: es.docViews.letGo, action: { label: es.docViews.undo, run: () => void this.back(host, gone) } });
  }

  private async back(host: ViewParagraphs, gone: LetGoIn): Promise<void> {
    // The paragraph that was let go, or another one, may still be saving to close.
    await host.free();
    const found = host.document() === gone.document ? goingBack(host.blocks(), gone) : null;
    const open = found && host.editable() ? host.open(found.place, { editable: () => undefined, lost: () => undefined }) : null;
    if (!found || !open) return this.refuse(gone.words);
    open.write(found.words);
    // Words that cannot be saved now are in the document's editor, which saves them as it saves typing.
    await open.save().catch(() => false);
    open.close();
  }

  private refuse(words: readonly Block[]): void {
    const typed = shownBlocks(words).map((block) => block.text).join('\n\n');
    const copy = (): void => void navigator.clipboard.writeText(typed).catch(reportError);
    this.notices.say({ text: es.docViews.notBack, stays: true, action: { label: es.docViews.copyLetGo, run: copy } });
  }
}
