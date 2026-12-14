import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import type { RelationScenes, TogetherPart, TogetherScene } from '../../engine/bindings';
import { asideOf, saidIdOf, sceneLabelOf, sceneNameOf, whysOf } from '../../rules/together';
import { type SaidChoice, TogetherSaid } from './root-said';

/** Every scene where the two are together, part by part, each with its menu to say who is in it: the detail of the page. */
@Component({
  selector: 'vv-together-list',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, TogetherSaid],
  template: `
    <div class="together-list">
      @for (part of data().parts; track part.branchId) {
        <div class="together-part">
          <span class="vv-meta">{{ part.location }}</span>
          <span class="together-scenes">
            @for (scene of part.scenes; track scene.number) {
              <span class="together-item">
                <span class="together-scene">
                  <ki-button variant="secondary" size="xs" [attr.aria-label]="name(part, scene)" (click)="opened.emit(scene)">{{ label(scene) }}</ki-button>
                  <span class="vv-meta together-why">{{ why(scene) }}</span>
                </span>
                <span class="together-said">
                  @if (scene.setAside) { <span class="vv-meta">{{ aside(scene) }}</span> }
                  <vv-together-said [scene]="scene" [members]="data().members" [anchor]="anchor(part, scene)" (chosen)="said.emit({ part, scene, choice: $event })" />
                </span>
              </span>
            }
          </span>
        </div>
      }
    </div>
  `,
  styleUrl: './root-together-list.css',
})
export class TogetherList {
  readonly data = input.required<RelationScenes>();
  readonly opened = output<TogetherScene>();
  readonly said = output<{ part: TogetherPart; scene: TogetherScene; choice: SaidChoice }>();
  private readonly words = es.together;

  protected label(scene: TogetherScene): string {
    return sceneLabelOf(scene, this.words);
  }

  protected name(part: TogetherPart, scene: TogetherScene): string {
    return sceneNameOf(part, scene, this.words);
  }

  protected why(scene: TogetherScene): string {
    return whysOf(this.data().members, scene, this.words);
  }

  protected aside(scene: TogetherScene): string {
    return asideOf(this.data().members, scene, this.words);
  }

  protected anchor(part: TogetherPart, scene: TogetherScene): string {
    return saidIdOf(part, scene);
  }
}
