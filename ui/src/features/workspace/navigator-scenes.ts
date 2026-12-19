import { ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { BranchNode } from '../../engine/bindings';
import { EditorBridge } from '../../state/editor-bridge';
import { SceneStore } from '../../state/scenes.store';
import { WorkStore } from '../../state/work.store';

/** The small chevron at the end of a part's row that opens its scenes; a part with one scene has none. */
@Component({
  selector: 'vv-scene-toggle',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  template: `
    @if (offered()) {
      <button type="button" class="vv-row-scenes" [attr.aria-pressed]="shown()" [attr.aria-label]="label()" [attr.title]="label()" (click)="scenes.toggle(row().id)">
        <ki-icon [name]="shown() ? 'chevron-down' : 'chevron-right'" aria-hidden="true" />
      </button>
    }
  `,
  styleUrl: './navigator-scenes.css',
  host: { style: 'display: contents' },
})
export class SceneToggle {
  readonly row = input.required<BranchNode>();
  protected readonly scenes = inject(SceneStore);
  protected readonly offered = computed(() => !this.row().container && this.scenes.hasScenes(this.row().id));
  protected readonly shown = computed(() => this.scenes.shown().has(this.row().id));
  protected readonly label = computed(() => fill(this.shown() ? es.scenes.collapse : es.scenes.expand, { label: this.row().label }));
}

/** The scenes of a part, one quiet row each under it, while the author has them open. */
@Component({
  selector: 'vv-scene-list',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <div class="vv-scene-rows" role="group" [hidden]="!open()" [attr.aria-label]="label()">
      @for (scene of rows(); track scene.index) {
        <button type="button" class="vv-scene-row" [style.padding-left.px]="indent() + 22" [attr.aria-label]="openLabel(scene.index)" (click)="reveal(scene.index)">
          {{ name(scene.index) }}<span class="vv-row-sub">{{ scene.excerpt }}</span>
        </button>
      }
    </div>
  `,
  styleUrl: './navigator-scenes.css',
  host: { style: 'display: contents' },
})
export class SceneList {
  readonly row = input.required<BranchNode>();
  readonly indent = input.required<number>();
  /** The part opened in the centre, so that a view or a page standing there gives way to it, even when it was the part open. */
  readonly opened = output<void>();
  private readonly store = inject(WorkStore);
  private readonly bridge = inject(EditorBridge);
  private readonly scenes = inject(SceneStore);
  protected readonly open = computed(() => !this.row().container && this.scenes.shown().has(this.row().id) && this.scenes.hasScenes(this.row().id));
  protected readonly rows = computed(() => (this.open() ? this.scenes.scenesOf(this.row().id) : []));
  protected readonly label = computed(() => fill(es.scenes.list, { label: this.row().label }));

  protected name(index: number): string {
    return fill(es.scenes.scene, { n: String(index + 1) });
  }

  protected openLabel(index: number): string {
    return fill(es.scenes.rowOpen, { n: String(index + 1) });
  }

  /** Opens the part and brings the scene into view. */
  protected async reveal(index: number): Promise<void> {
    const row = this.row();
    if (this.store.current()?.id !== row.id) await this.store.activate(row);
    if (this.store.current()?.id !== row.id) return;
    this.opened.emit();
    setTimeout(() => this.bridge.editor?.revealScene(index), 0);
  }
}
