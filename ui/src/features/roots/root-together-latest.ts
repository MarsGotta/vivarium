import { ChangeDetectionStrategy, Component, input, output, signal } from '@angular/core';
import { KiBadge, KiIcon, KiIconButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { TogetherMember, TogetherPart, TogetherScene } from '../../engine/bindings';
import { presenceLine, sceneNameOf } from '../../rules/together';
import { type SaidChoice, SceneDetail } from './root-scene-detail';

/** A scene of the latest ones the two share: where it is, which scene, why both count, and whether it is published. */
export interface LatestScene {
  readonly key: string;
  readonly part: TogetherPart;
  readonly scene: TogetherScene;
  /** Whether its part is firm: published, or approved where the work comes out together. */
  readonly published: boolean;
  /** The word for an approved part, which is not «publicada». */
  readonly approved: string | null;
}

/**
 * «Últimas escenas juntas» (PropRelacion): one row for each of the latest scenes, with the part in short («8 · Aida (III)»), the
 * scene by its title and who is in it in plain words («narra Aida, se hablan»), and a draft with its badge. A quiet button at the
 * end of a row opens the scene's detail, where who is in it is corrected.
 */
@Component({
  selector: 'vv-together-latest',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBadge, KiIcon, KiIconButton, SceneDetail],
  template: `
    @for (row of rows(); track row.key) {
      <div class="pr-scene">
        <span class="vv-meta">{{ row.part.short }}</span>
        <span class="scene-line"><button type="button" class="scene-name" [attr.aria-label]="name(row)" (click)="opened.emit(row.scene)">{{ label(row) }}</button>@if (presence(row); as line) { · <span class="vv-meta">{{ line }}</span>}</span>
        <span class="scene-end">
          @if (row.published) {
            <span class="vv-meta">{{ row.approved ?? copy.published }}</span>
          } @else {
            <ki-badge size="xs">{{ copy.draftBadge }}</ki-badge>
          }
          <ki-icon-button variant="quaternary" size="xs" class="scene-detail-toggle" [label]="copy.detail" [attr.aria-expanded]="shown() === row.key" (click)="toggle(row.key)">
            <ki-icon [name]="shown() === row.key ? 'chevron-up' : 'chevron-down'" />
          </ki-icon-button>
        </span>
      </div>
      @if (shown() === row.key) {
        <vv-scene-detail [part]="row.part" [scene]="row.scene" [members]="members()" (chosen)="said.emit({ part: row.part, scene: row.scene, choice: $event })" (opened)="opened.emit(row.scene)" />
      }
    }
  `,
  styleUrl: './root-together.css',
})
export class TogetherLatest {
  readonly rows = input.required<readonly LatestScene[]>();
  readonly members = input.required<readonly TogetherMember[]>();
  readonly opened = output<TogetherScene>();
  readonly said = output<{ part: TogetherPart; scene: TogetherScene; choice: SaidChoice }>();
  protected readonly copy = es.together;
  /** The row whose detail is open. */
  protected readonly shown = signal<string | null>(null);

  protected toggle(key: string): void {
    this.shown.update((now) => (now === key ? null : key));
  }

  /** The scene by its title, or by its number when its text gives none. */
  protected label(row: LatestScene): string {
    return row.scene.title ?? fill(this.copy.sceneName, { number: String(row.scene.number) });
  }

  protected name(row: LatestScene): string {
    return sceneNameOf(row.part, row.scene, this.copy);
  }

  protected presence(row: LatestScene): string {
    return presenceLine(this.members(), row.scene, this.copy.presence);
  }
}
