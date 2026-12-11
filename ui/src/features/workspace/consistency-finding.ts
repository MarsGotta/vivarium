import { ChangeDetectionStrategy, Component, computed, inject, input, signal } from '@angular/core';
import { KiBadge, KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import type { Comment, CommentReason } from '../../engine/bindings';
import { CommentsStore } from '../../state/comments.store';
import { WorkStore } from '../../state/work.store';

@Component({
  selector: 'vv-consistency-finding',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBadge, KiButton],
  templateUrl: './consistency-finding.html',
  styleUrl: './consistency-finding.css',
})
export class ConsistencyFinding {
  readonly item = input.required<Comment>();
  private readonly work = inject(WorkStore);
  protected readonly asking = signal(false);
  protected readonly comments = inject(CommentsStore);
  protected readonly copy = es.comments;
  protected readonly contradiction = es.consistency.contradiction;
  protected readonly root = computed(() => {
    const catalogue = this.work.roots.catalogue;
    const id = this.item().root;
    return catalogue.hasValue() ? catalogue.value().roots.find((root) => root.id === id) : undefined;
  });
  protected readonly wording = computed(() => {
    const text = this.item().rationale;
    const name = this.root()?.name;
    const at = name ? text.indexOf(name) : -1;
    return at < 0 || !name ? { before: text, after: '', inline: false } :
      { before: text.slice(0, at), after: text.slice(at + name.length), inline: true };
  });

  protected openRoot(id: string, event: Event): void {
    event.preventDefault();
    void this.work.enterRoots(() => this.work.roots.open(id));
  }

  protected reject(reason: CommentReason | null): void {
    this.asking.set(false);
    this.comments.confirming.set(this.item());
    this.comments.reject(reason);
  }
}
