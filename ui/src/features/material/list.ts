import { ChangeDetectionStrategy, Component, computed, input, output, inject } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { CanonDocument } from '../../engine/bindings';
import { linesText, shareText } from '../../rules/material/canon';
import { iconOf, rowMeta } from '../../rules/material/material';
import { shelvesOf } from '../../rules/material/shelf';
import { CloudStore } from '../../state/cloud/cloud.store';

/** The canon documents of the work, and the way to bring a transcript in. */
@Component({
  selector: 'vv-canon-list',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon],
  templateUrl: './list.html',
  styleUrl: './list.css',
})
export class CanonList {
  readonly documents = input.required<readonly CanonDocument[]>();
  readonly opened = input<string | null>(null);
  /** What the work calls the view. */
  readonly name = input('');
  readonly open = output<string>();
  readonly add = output<void>();
  protected readonly copy = es.canon;
  protected readonly words = es.material;
  /** What the foot says of the list, by the name the view goes by. */
  protected readonly foot = computed(() => {
    if (this.name() === this.words.viewName || !this.name()) return this.words.footer;
    return fill(this.cloud.connected() ? this.words.footerNamed : this.words.footerNamedHere, { name: this.name() });
  });
  private readonly cloud = inject(CloudStore);
  protected readonly groups = computed(() => shelvesOf(this.documents(), this.name()).map(({ label, transcripts, items }) => ({
    label, items: items.map(({ document, row }) => ({ document, row, meta: transcripts ? shareText(document.attributed, document.lines) : rowMeta(document), icon: this.iconFor(document, transcripts) })),
  })));

  /** A transcript has an icon only in a view that goes by the material's own name. */
  private iconFor(document: CanonDocument, transcript: boolean): string | null {
    if (!transcript) return iconOf(document.kind);
    return this.name() === this.words.viewName ? iconOf('transcript') : null;
  }

  protected count(document: CanonDocument): string {
    return `${linesText(document.lines)} · ${fill(this.copy.attributed, { count: String(document.attributed) })}`;
  }

  protected proposed(document: CanonDocument): string {
    return document.proposed === 1 ? this.copy.oneProposed : fill(this.copy.proposed, { count: String(document.proposed) });
  }
}
