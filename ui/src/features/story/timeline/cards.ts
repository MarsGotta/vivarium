import { ChangeDetectionStrategy, Component, computed, inject, input, resource } from '@angular/core';
import { es, fill } from '../../../copy/es';
import type { Timeline } from '../../../engine/bindings';
import { Engine } from '../../../engine/engine.service';
import { markdownLine } from '../../../rules/markdown';
import { firstSentences, partNames, planBlocks } from '../../../rules/documents/preparation';
import { cardDay, mostAway, partBefore, partShort } from '../../../rules/story/timeline-days';
import { OpenWorkStore } from '../../../state/tree/open-work.store';

/** The three cards under the chronology, in both orders (Cronologia): this day, the open threads, where the days come from. */
@Component({
  selector: 'vv-timeline-cards',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <div class="cards">
      <div class="vv-card"><p class="vv-eyebrow">{{ copy.days.thisDayTitle }}</p><p class="body">{{ dayText() }}</p></div>
      <div class="vv-card"><p class="vv-eyebrow">{{ copy.days.waitingTitle }}</p><p class="body">{{ waitingText() }}</p></div>
      <div class="vv-card"><p class="vv-eyebrow">{{ copy.days.sourceTitle }}</p><p class="body">{{ copy.days.source }}</p></div>
    </div>
  `,
  styles: `
    :host { display: block; }

    .cards {
      display: grid;
      grid-template-columns: repeat(3, minmax(0, 1fr));
      gap: var(--vv-s4);
    }

    .vv-card { padding: 14px var(--vv-s4); }
    .vv-card .vv-eyebrow { margin: 0 0 6px; }

    .body {
      margin: 0;
      font-size: var(--vv-text-ui);
      line-height: var(--vv-s5);
    }
  `,
})
export class TimelineCards {
  readonly view = input.required<Timeline>();
  /** The part open in the editor, when one is. */
  readonly current = input<string | null>(null);
  protected readonly copy = es.timeline;
  private readonly engine = inject(Engine);
  private readonly openWork = inject(OpenWorkStore);
  /** The plan of the part's episode, as Preparar reads it (a part still to write), else the first lines the Escaleta keeps. */
  private readonly preparation = resource({
    params: () => {
      const [work, part] = [this.openWork.id(), this.current()];
      return work && part ? { work, part } : undefined;
    },
    loader: ({ params }) => this.engine.branchPreparation(params.work, params.part).catch(() => null),
  });
  private readonly outline = resource({
    params: () => {
      const work = this.openWork.id();
      return work ? { work } : undefined;
    },
    loader: ({ params }) => this.engine.outlineStructure(params.work),
  });
  /**
   * What the plan says happens in the open part, in one sentence: only the plan's item that names the part (the same item
   * Preparar folds to), never a line about something else; nothing when the plan does not name it.
   */
  private readonly plan = computed(() => {
    const part = this.view().parts.find((item) => item.id === this.current());
    if (!part) return '';
    const plan = this.planOf(part.id);
    const names = [...partNames(this.openWork.work()?.nodes ?? [], part.id), partShort(part)];
    const own = planBlocks(plan).find((block) => names.some((name) => block.lead?.includes(name)));
    return own ? firstSentences(markdownLine(own.text), 1).replace(/[.…]+$/u, '') : '';
  });

  /** The plan text the part is read in: Preparar's, or the first lines the Escaleta keeps of its section. */
  private planOf(id: string): string {
    const prepared = this.preparation.hasValue() ? this.preparation.value()?.plan : null;
    if (prepared) return prepared;
    const sections = this.outline.hasValue() ? this.outline.value().sections : [];
    return sections.find((section) => section.rows.some((row) => row.id === id))?.plan ?? '';
  }

  /** «Domingo 28 de noviembre: la mañana en casa de Edith… Antes va 8 (III).» */
  protected readonly dayText = computed(() => {
    const view = this.view();
    const part = view.parts.find((item) => item.id === this.current());
    const episode = part?.episode == null ? undefined : view.episodes[part.episode];
    if (!part || !episode) return this.copy.days.noDay;
    const [day, plan] = [cardDay(episode.from), this.plan()];
    const said = plan ? fill(this.copy.days.dayWith, { day, plan }) : fill(this.copy.days.dayAlone, { day });
    const before = partBefore(view, part.id);
    if (!before) return said;
    const then = before.day ? fill(this.copy.days.beforeOn, { part: before.name, day: before.day }) : fill(this.copy.days.before, { part: before.name });
    return `${said} ${then}`;
  });
  /** «Pañuelo de Edith lleva 6 capítulos sin volver. Decide dónde se cumple o ciérralo.» */
  protected readonly waitingText = computed(() => {
    const thread = mostAway(this.view());
    const level = this.view().groupLevel;
    if (!thread?.away) return this.copy.days.noneWaiting;
    const group = thread.away === 1 ? level?.noun ?? '' : level?.plural ?? '';
    return fill(this.copy.days.waiting, { name: thread.root.name, count: String(thread.away), group }).replace(/\s{2,}/gu, ' ');
  });
}
