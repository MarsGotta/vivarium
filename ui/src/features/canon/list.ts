import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { CanonDocument } from '../../engine/bindings';
import { canonGroups, countText, shareText } from '../../rules/canon';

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
  readonly notice = input('');
  readonly failed = input(false);
  readonly open = output<string>();
  readonly imported = output<{ readonly name: string; readonly bytes: readonly number[] }>();
  protected readonly copy = es.canon;
  /** The documents under their headings: «Temporada 1» for a series' transcripts, «Documentos» for the rest. */
  protected readonly groups = computed(() => canonGroups(this.documents(), this.copy));

  /** How much of the document says who speaks, as a share of its lines: «0 %» while none does. */
  protected share(document: CanonDocument): string {
    return shareText(document.attributed, document.lines);
  }

  protected count(document: CanonDocument): string {
    return `${fill(this.copy.lines, { count: countText(document.lines) })} · ${fill(this.copy.attributed, { count: String(document.attributed) })}`;
  }

  protected proposed(document: CanonDocument): string {
    return fill(this.copy.proposed, { count: String(document.proposed) });
  }

  /** Reads the file the author chose, as bytes, so the engine keeps the original as it came. */
  protected async pick(field: HTMLInputElement): Promise<void> {
    const file = field.files?.[0];
    field.value = '';
    if (!file) return;
    const bytes = Array.from(new Uint8Array(await file.arrayBuffer()));
    this.imported.emit({ name: file.name, bytes });
  }
}
