import { ChangeDetectionStrategy, Component, DestroyRef, computed, inject, input } from '@angular/core';
import { es } from '../../../copy/es';
import { arcCells, cellText, stripOf } from '../../../rules/story/story';
import { StoryChecksStore } from '../../../state/review/story-checks.store';

/**
 * What a root does part by part, as the root card shows it: for a character, one cell for each part,
 * filled when it moves something and hollow when it does not appear; for an arc, the parts that advance
 * it. It reads the author's recorded function and says nothing for a root the story does not follow.
 */
@Component({
  selector: 'vv-function-strip',
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './function-strip.html',
  styleUrl: './function-strip.css',
})
export class FunctionStrip {
  readonly rootId = input.required<string>();
  private readonly checks = inject(StoryChecksStore);
  protected readonly copy = es.story;

  constructor() {
    this.checks.watch(inject(DestroyRef));
  }

  protected readonly cells = computed(() => {
    const found = this.checks.functions();
    const parts = found?.parts ?? [];
    // Nothing is drawn until the author has looked at what the characters move in some part.
    if (!parts.some((part) => part.recorded)) return null;
    const character = stripOf(found, this.rootId());
    if (character) {
      return {
        title: this.copy.strip,
        cells: character.cells.map((cell, at) => ({ state: cell.state, label: cellText(cell, parts[at]?.label ?? '') })),
      };
    }
    const advanced = arcCells(found, this.rootId());
    if (!advanced) return null;
    return {
      title: this.copy.arcStrip,
      cells: advanced.map((yes, at) => ({
        state: yes ? 'moved' : 'absent',
        label: `${parts[at]?.label ?? ''}: ${yes ? this.copy.arcAdvanced : this.copy.arcQuiet}`,
      })),
    };
  });
}
