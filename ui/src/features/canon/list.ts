import { ChangeDetectionStrategy, Component, computed, input, output, inject } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { CanonDocument } from '../../engine/bindings';
import { canonGroups, linesText, shareText } from '../../rules/canon';
import { iconOf, isMaterial, materialGroups, rowMeta } from '../../rules/material';
import { CloudStore } from '../../state/cloud.store';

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
  /** The material under its kinds, then the canon's documents under their seasons, apart. */
  protected readonly groups = computed(() => {
    const documents = this.documents();
    const things = materialGroups(documents.filter((item) => isMaterial(item.id))).map((group) => ({
      label: group.label, items: group.items.map((document) => ({ document, row: document.title, meta: rowMeta(document), icon: iconOf(document.kind) })),
    }));
    const canon = canonGroups(documents.filter((item) => !isMaterial(item.id)), this.copy).map((group) => ({
      label: group.label,
      items: group.items.map((item) => ({ document: item.document, row: item.name.row, meta: shareText(item.document.attributed, item.document.lines), icon: this.name() === this.words.viewName ? iconOf('transcript') : null })),
    }));
    // Transcripts with no season would fall under the material's own heading: they go under the view's name.
    const taken = new Set(things.map((group) => group.label));
    return [...things, ...canon.map((group) => (taken.has(group.label) ? { ...group, label: this.name() || this.copy.title } : group))];
  });

  protected count(document: CanonDocument): string {
    return `${linesText(document.lines)} · ${fill(this.copy.attributed, { count: String(document.attributed) })}`;
  }

  protected proposed(document: CanonDocument): string {
    return document.proposed === 1 ? this.copy.oneProposed : fill(this.copy.proposed, { count: String(document.proposed) });
  }
}
