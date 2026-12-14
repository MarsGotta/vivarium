import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiBadge } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { TogetherMember, TogetherPart, TogetherScene } from '../../engine/bindings';
import { presenceLine, sceneNameOf } from '../../rules/together';

/** A scene of the latest ones the two share: where it is, which scene, why both count, and whether it is published. */
export interface LatestScene {
  readonly key: string;
  readonly part: TogetherPart;
  readonly scene: TogetherScene;
  readonly published: boolean;
}

/**
 * «Últimas escenas juntas» (PropRelacion): one row for each of the latest scenes, with the part in short («8 · Anya (III)»), the
 * scene and who is in it in plain words («narra Anya, se hablan»), and a draft with its badge.
 */
@Component({
  selector: 'vv-together-latest',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBadge],
  template: `
    @for (row of rows(); track row.key) {
      <div class="pr-scene">
        <span class="vv-meta">{{ row.part.short }}</span>
        <span class="scene-line"><button type="button" class="scene-name" [attr.aria-label]="name(row)" (click)="opened.emit(row.scene)">{{ label(row) }}</button>@if (presence(row); as line) { · <span class="vv-meta">{{ line }}</span>}</span>
        @if (row.published) {
          <span class="vv-meta">{{ copy.published }}</span>
        } @else {
          <ki-badge size="xs">{{ copy.draftBadge }}</ki-badge>
        }
      </div>
    }
  `,
  styleUrl: './root-together.css',
})
export class TogetherLatest {
  readonly rows = input.required<readonly LatestScene[]>();
  readonly members = input.required<readonly TogetherMember[]>();
  readonly opened = output<TogetherScene>();
  protected readonly copy = es.together;

  protected label(row: LatestScene): string {
    return fill(this.copy.sceneName, { number: String(row.scene.number) });
  }

  protected name(row: LatestScene): string {
    return sceneNameOf(row.part, row.scene, this.copy);
  }

  protected presence(row: LatestScene): string {
    return presenceLine(this.members(), row.scene, this.copy.presence);
  }
}
