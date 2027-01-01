import { ChangeDetectionStrategy, Component, computed, inject, input, output, resource, signal } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { CanonDocumentView, MaterialUse } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { iconOf, staysWords, usedWords } from '../../rules/material/material';
import { MaterialStore } from '../../state/material/material.store';
import { QuestionDialog } from '../../shared/question-dialog';

/** Where a thing is used, who speaks in it, and taking it out. */
@Component({
  selector: 'vv-material-used',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton, QuestionDialog],
  templateUrl: './used-in.html',
  styleUrl: './used-in.css',
})
export class MaterialUsed {
  readonly workId = input.required<string>();
  readonly view = input.required<CanonDocumentView>();
  readonly revision = input(0);
  readonly openUse = output<MaterialUse>();
  readonly closed = output<void>();
  readonly join = output<{ readonly name: string; readonly element: HTMLElement }>();
  /** The thing was taken out; true when it can be taken back. */
  readonly removed = output<{ readonly id: string; readonly title: string; readonly undo: boolean }>();

  private readonly engine = inject(Engine);
  private readonly material = inject(MaterialStore);
  protected readonly copy = es.material;
  protected readonly asking = signal<readonly MaterialUse[] | null>(null);
  protected readonly failed = signal(false);
  protected readonly uses = resource({
    params: () => ({ work: this.workId(), id: this.view().document.id, revision: this.revision() }),
    loader: ({ params }) => this.engine.materialUsage(params.work, params.id),
  });
  protected readonly speakers = computed(() => [...new Set(this.view().lines.flatMap((line) => line.speaker ? [line.speaker] : []))]);
  protected readonly spoken = computed(() => ['interview', 'transcript'].includes(this.view().document.kind ?? ''));
  protected readonly icon = computed(() => iconOf(this.view().document.kind));
  protected readonly title = computed(() => this.view().document.title);
  protected readonly removeHeading = computed(() => fill(this.copy.removeTitle, { title: this.title() }));

  protected used(use: MaterialUse): string {
    return usedWords(use.quotes, use.facts);
  }

  protected stays(uses: readonly MaterialUse[]): string {
    return staysWords(uses, this.title());
  }

  /** What nothing uses goes without asking, and can be taken back. */
  protected async remove(): Promise<void> {
    this.failed.set(false);
    const uses = await this.engine.materialUsage(this.workId(), this.view().document.id).catch(() => null);
    if (!uses) this.failed.set(true);
    else if (uses.length) this.asking.set(uses);
    else await this.confirm(true);
  }

  protected async confirm(undo: boolean): Promise<void> {
    const { id, title } = this.view().document;
    this.asking.set(null);
    this.failed.set(false);
    try {
      await this.material.remove(this.workId(), id);
      this.removed.emit({ id, title, undo });
    } catch {
      this.failed.set(true);
    }
  }
}
