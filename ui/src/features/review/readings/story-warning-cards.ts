import { ChangeDetectionStrategy, Component, effect, inject, untracked } from '@angular/core';
import { es } from '../../../copy/es';
import { NormStore } from '../../../state/language/norm.store';
import { StoryWarningsStore } from '../../../state/review/story-warnings.store';
import { StoryWarningCard } from './story-warning-card';

/** The warnings of the part's scenes about the story's time and about who knows what: one card each, none when all agree. */
@Component({
  selector: 'vv-story-warning-cards',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [StoryWarningCard],
  template: `
    @for (warning of story.warnings(); track $index) {
      <vv-story-warning-card [warning]="warning" />
    }
    @if (story.failed()) {
      <span class="vv-meta" role="status">{{ failed }}</span>
    }
  `,
  styles: ':host { display: contents; }',
})
export class StoryWarningCards {
  protected readonly story = inject(StoryWarningsStore);
  protected readonly failed = es.storyChecks.failed;
  private readonly norm = inject(NormStore);

  constructor() {
    // Every new check of the part reads its scenes again.
    effect(() => {
      const craft = this.norm.craft();
      untracked(() => (craft ? void this.story.load() : this.story.clear()));
    });
  }
}
