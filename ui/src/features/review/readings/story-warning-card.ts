import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { KiBadge, KiButton } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { StoryWarning } from '../../../engine/bindings';
import { isTime, sceneWhere, warningFix, warningText } from '../../../rules/review/story-warnings';

/** One warning of Revisar about the scenes: the words that show it, where it is and what to do. The author decides. */
@Component({
  selector: 'vv-story-warning-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBadge, KiButton],
  templateUrl: './story-warning-card.html',
  styleUrl: './story-warning-card.css',
})
export class StoryWarningCard {
  readonly warning = input.required<StoryWarning>();
  protected readonly copy = es.storyChecks;
  protected readonly badge = computed(() => (isTime(this.warning()) ? this.copy.timeBadge : this.copy.ledgerBadge));
  protected readonly where = computed(() => sceneWhere(this.warning().at));
  protected readonly text = computed(() => warningText(this.warning()));
  protected readonly fix = computed(() => warningFix(this.warning()));

  /** Brings the scene's divider into view in the editor. */
  protected goTo(): void {
    const dividers = document.querySelectorAll('.vv-prose .vv-scene');
    dividers.item(this.warning().at.scene)?.scrollIntoView({ block: 'center' });
  }
}
