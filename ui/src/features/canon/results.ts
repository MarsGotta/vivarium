import { initials } from '../../rules/connections';
import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { CanonHit, CanonSearch } from '../../engine/bindings';
import { whoOf } from '../../rules/canon';
import { linesText } from '../../rules/canon';
import { Wait } from '../../shared/wait';

/** The lines that answer a search, each with where it is and the way to its document. */
@Component({
  selector: 'vv-canon-results',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, Wait],
  templateUrl: './results.html',
  styleUrl: './results.css',
})
export class CanonResults {
  readonly search = input<CanonSearch | null>(null);
  readonly failed = input(false);
  readonly open = output<{ readonly document: string; readonly line: string }>();
  protected readonly copy = es.canon;
  protected readonly total = computed(() => {
    const found = this.search();
    if (!found) return '';
    const count = String(found.total);
    return found.hits.length < found.total ? fill(this.copy.resultsMore, { shown: String(found.hits.length), count }) : linesText(found.total);
  });

  protected ini(name: string | null): string | null {
    return name ? initials(name) : null;
  }

  protected who(hit: CanonHit): string {
    return whoOf(hit.line.speaker, hit.line.addressee) || this.copy.narration;
  }

  /** The document, the episode and the scene, as far as the line has them. */
  protected where(hit: CanonHit): string {
    return [hit.documentTitle, hit.episode, hit.scene].filter((part): part is string => Boolean(part)).join(' · ');
  }
}
