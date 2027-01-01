import { ChangeDetectionStrategy, Component, input, output, signal } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { es } from '../../copy/es';
import type { RelationScenes, TogetherPart, TogetherScene } from '../../engine/bindings';
import { asideOf, saidIdOf, sceneLabelOf, sceneNameOf, whysOf } from '../../rules/roots/together';
import { type SaidChoice, SceneDetail } from './root-scene-detail';

/** Every scene where the two are together, part by part, each with its detail to say who is in it: the full list behind the page. */
@Component({
  selector: 'vv-together-list',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton, SceneDetail],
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
                  <ki-icon-button [id]="anchor(part, scene)" variant="quaternary" size="xs" class="scene-detail-toggle" [label]="copy.detail" [attr.aria-expanded]="shown() === anchor(part, scene)" (click)="toggle(anchor(part, scene))">
                    <ki-icon [name]="shown() === anchor(part, scene) ? 'chevron-up' : 'chevron-down'" />
                  </ki-icon-button>
                </span>
              </span>
              @if (shown() === anchor(part, scene)) {
                <vv-scene-detail [part]="part" [scene]="scene" [members]="data().members" (chosen)="said.emit({ part, scene, choice: $event })" (opened)="opened.emit(scene)" />
              }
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
  protected readonly copy = es.together;
  /** The scene whose detail is open. */
  protected readonly shown = signal<string | null>(null);

  protected toggle(key: string): void {
    this.shown.update((now) => (now === key ? null : key));
  }

  protected label(scene: TogetherScene): string {
    return sceneLabelOf(scene, this.copy);
  }

  protected name(part: TogetherPart, scene: TogetherScene): string {
    return sceneNameOf(part, scene, this.copy);
  }

  protected why(scene: TogetherScene): string {
    return whysOf(this.data().members, scene, this.copy);
  }

  protected aside(scene: TogetherScene): string {
    return asideOf(this.data().members, scene, this.copy);
  }

  protected anchor(part: TogetherPart, scene: TogetherScene): string {
    return saidIdOf(part, scene);
  }
}
