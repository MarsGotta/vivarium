import { ChangeDetectionStrategy, Component, computed, inject, input, output, resource } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import { Engine } from '../../engine/engine.service';
import { type ChangeRow, changeParagraphs, changeWhen, destinationOf, joinedFrom } from '../../rules/cloud';
import { CloudStore } from '../../state/cloud.store';
import { CloudOpener } from './cloud-opener';

/** The detail of one change at the right: what was added and taken out, «Abrir» and «Ver versiones», or «Recuperar el árbol». */
@Component({
  selector: 'vv-cloud-detail',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  templateUrl: './cloud-detail.html',
  styleUrl: './cloud-detail.css',
})
export class CloudDetail {
  readonly row = input.required<ChangeRow>();
  readonly closed = output();
  private readonly engine = inject(Engine);
  private readonly cloud = inject(CloudStore);
  protected readonly opener = inject(CloudOpener);
  protected readonly copy = es.cloud;
  protected readonly when = computed(() => {
    const { at, device } = this.row();
    return `${device} · ${changeWhen(at, this.cloud.now())}`;
  });
  /** A deleted tree that can still come back. */
  protected readonly deleted = computed(() => {
    const folder = this.row().removedTree;
    return folder === null ? null : this.cloud.deleted().find((tree) => tree.folder === folder) ?? null;
  });
  private readonly detail = resource({
    params: () => (this.row().removedTree === null ? this.row() : undefined),
    loader: ({ params }) => this.engine.cloudChange(params.id, params.path),
  });
  protected readonly failed = computed(() => this.detail.error() !== undefined);
  protected readonly paragraphs = computed(() => {
    if (!this.detail.hasValue()) return null;
    const { before, after } = this.detail.value();
    return before === null && after === null ? null : changeParagraphs(before, after);
  });
  /** Of a joined text: each new paragraph and where it came from. */
  protected readonly joined = computed(() => (this.detail.hasValue() ? this.detail.value().joined : []));
  protected readonly from = joinedFrom;
  protected readonly unread = computed(() => this.detail.hasValue() && this.paragraphs() === null);
  protected readonly to = computed(() => destinationOf(this.row().path));
  protected readonly versioned = computed(() => {
    const kind = this.to()?.kind;
    return kind === 'branch' || kind === 'document';
  });

  protected recover(): void {
    const tree = this.deleted();
    if (!tree) return;
    void this.cloud.recover(tree.folder, tree.title ?? this.copy.kind.tree);
    this.closed.emit();
  }

}
