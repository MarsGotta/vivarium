import { ChangeDetectionStrategy, Component, computed, inject, input, output, resource } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import { Engine } from '../../engine/engine.service';
import { asRead, type ChangeRow, changeWhen, changeWords, destinationOf, joinedFrom, openWords, removedWhy } from '../../rules/cloud/cloud';
import { CloudStore } from '../../state/cloud/cloud.store';
import { CloudOpener } from './cloud-opener';

/** The detail of one change at the right: what was added and taken out, «Abrir la parte» and «Ver versiones», or «Recuperar el árbol». */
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
  protected readonly why = computed(() => removedWhy(this.row()));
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
  protected readonly changed = computed(() => (this.detail.hasValue() ? changeWords(this.row(), this.detail.value()) : null));
  /** Of a joined text: each new paragraph and where it came from. */
  protected readonly joined = computed(() => (this.detail.hasValue() ? this.detail.value().joined : []));
  protected readonly from = joinedFrom;
  protected readonly asRead = asRead;
  protected readonly unread = computed(() => this.detail.hasValue() && this.changed() === null);
  protected readonly to = computed(() => destinationOf(this.row().path));
  protected readonly open = computed(() => openWords(this.row()));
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
