import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { TimelineScene } from '../../../engine/bindings';
import type { PlacedScene, TimelineLayout } from '../../../rules/story/timeline';
import type { TimelineTips } from '../../../rules/story/timeline-tips';
import { Opens } from '../../../shared/opens';
import { Tip } from '../../../shared/tip';
import type { Selection } from './selection';

/** The scenes of each part, in a lane under it: when and where each happens, and a calm mark when Revisar has something to ask. */
@Component({
  selector: 'vv-timeline-scenes',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, Opens, Tip],
  templateUrl: './scenes.html',
  styleUrl: './scenes.css',
})
export class TimelineScenes {
  readonly layout = input.required<TimelineLayout>();
  readonly tips = input.required<TimelineTips>();
  readonly picked = output<Selection>();
  readonly openPart = output<string>();
  protected readonly copy = es.storyChecks.timeline;

  protected when(scene: TimelineScene): string {
    return scene.when ?? this.copy.noWhen;
  }

  protected label(placed: PlacedScene): string {
    const base = fill(this.copy.sceneLabel, { n: String(placed.scene.index + 1), part: placed.partLabel, when: this.when(placed.scene) });
    return placed.scene.warned ? `${base}. ${this.copy.warned}` : base;
  }
}
