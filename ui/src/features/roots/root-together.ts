import { ChangeDetectionStrategy, Component, computed, inject, resource, signal } from '@angular/core';
import { es, fill } from '../../copy/es';
import type { PresenceScope, TogetherPart, TogetherScene } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { chapterHolding, chaptersOf, episodeDots, type Presence, sceneTally, spokenList } from '../../rules/roots/connections';
import { firmWord } from '../../rules/phrases';
import { RootStore } from '../../state/roots/root.store';
import { PresenceStore } from '../../state/story/presence.store';
import { PresenceCheck } from '../team';
import { type SaidChoice } from './root-scene-detail';
import { TogetherList } from './root-together-list';
import { type LatestScene, TogetherLatest } from './root-together-latest';
import { WorkStore } from '../../state/writing/work.store';
import { CentreStore } from '../../state/shell/centre.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';
import { Wait } from '../../shared/wait';

/**
 * The three latest scenes together, newest first, each from a different chapter while there are enough chapters (fix pass S44): three
 * rows that read the same say less than three moments of the story.
 */
function latestThree(newest: readonly LatestScene[], holders: ReadonlyMap<string, string>): LatestScene[] {
  const chosen: LatestScene[] = [];
  const chapters = new Set<string>();
  for (const row of newest) {
    const chapter = holders.get(row.part.branchId) ?? row.part.branchId;
    if (chosen.length < 3 && !chapters.has(chapter)) {
      chosen.push(row);
      chapters.add(chapter);
    }
  }
  const rest = newest.filter((row) => !chosen.includes(row)).slice(0, 3 - chosen.length);
  const order = new Map(newest.map((row, at) => [row, at] as const));
  return [...chosen, ...rest].sort((a, b) => (order.get(a) ?? 0) - (order.get(b) ?? 0));
}

/** Where a relationship happens: the scenes that name both of its members, part by part. */
@Component({
  selector: 'vv-root-together',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [PresenceCheck, TogetherLatest, TogetherList, Wait],
  templateUrl: './root-together.html',
  styleUrl: './root-together.css',
})
export class RootTogether {
  private readonly work = inject(WorkStore);
  private readonly centre = inject(CentreStore);
  private readonly openWork = inject(OpenWorkStore);
  protected readonly copy = es.together;
  protected readonly stripLabel = computed(() => (this.openWork.work()?.installments === false ? this.copy.stripLabelTogether : this.copy.stripLabel));
  private readonly engine = inject(Engine);
  protected readonly roots = inject(RootStore);
  private readonly presence = inject(PresenceStore);
  /** Asked only for a relationship, once its work and root are open. */
  protected readonly report = resource({
    params: () => {
      const work = this.openWork.id();
      const view = this.roots.view();
      return work && view && !view.summary.malformed && this.roots.type()?.relation
        ? { work, root: view.summary.id, revision: view.revision } : undefined;
    },
    loader: ({ params }) => this.engine.relationScenes(params.work, params.root),
  });
  /**
   * What the engine found, without the plans: an episode's plan names its people but holds no scene, so it is neither listed nor
   * counted as one (U22). Every count on the page is then of scenes.
   */
  protected readonly data = computed(() => {
    if (!this.report.hasValue()) return null;
    const found = this.report.value();
    const plans = new Set(this.nodes().filter((node) => node.level.holdsPlan).map((node) => node.id));
    const parts = found.parts.filter((part) => !plans.has(part.branchId));
    return { ...found, parts, scenes: parts.reduce((all, part) => all + part.scenes.filter((scene) => !scene.setAside).length, 0) };
  });
  protected readonly loading = computed(() => this.report.isLoading());
  protected readonly unavailable = computed(() => (this.report.error() ? this.copy.unavailable : null));
  protected readonly failed = signal(false);
  /** The complete list of scenes, each with its menu: the detail the strip and the latest three lead to. */
  protected readonly all = signal(false);
  private readonly nodes = computed(() => this.openWork.work()?.nodes ?? []);
  protected readonly episodes = computed(() => episodeDots(this.nodes(), new Set((this.data()?.parts ?? []).map((part) => part.branchId))));
  protected readonly latest = computed<LatestScene[]>(() => {
    const nodes = new Map(this.nodes().map((node) => [node.id, node] as const));
    const rows = (this.data()?.parts ?? []).flatMap((part) => part.scenes.map((scene) => ({
      key: `${part.branchId}-${scene.number}`, part, scene, published: nodes.get(part.branchId)?.firm === true, word: firmWord(nodes.get(part.branchId)),
    })));
    const counted = rows.filter((row) => !row.scene.setAside).reverse();
    // The scenes of the chapters the strip draws come first; a plan's or an eve's only when the chapters hold fewer than three.
    const chapters = new Set(chaptersOf(this.nodes()).map((chapter) => chapter.id));
    const holders = new Map(this.nodes().map((node) => [node.id, chapterHolding(chapters, node) ?? node.parentId ?? ''] as const));
    const inChapters = counted.filter((row) => chapters.has(holders.get(row.part.branchId) ?? ''));
    return latestThree(inChapters.length >= 3 ? inChapters : counted, holders);
  });
  /** How many episodes the canon keeps: the scenes of before, which the link names by them (fix pass S44). */
  private readonly canon = resource({
    params: () => {
      const work = this.openWork.id();
      return work && this.shown() ? { work } : undefined;
    },
    loader: ({ params }) => this.engine.canonDocuments(params.work),
  });
  protected readonly canonLink = computed(() => {
    const count = this.canon.hasValue() ? this.canon.value().length : 0;
    if (!count) return null;
    return count === 1 ? this.copy.inCanonOne : fill(this.copy.inCanon, { episodes: fill(es.canon.count.many, { count: String(count) }) });
  });
  /**
   * The link to every scene, in numbers the strip's line agrees with: «Ver la escena», «Ver las 2 escenas», and when some stand
   * outside the chapters the strip draws, where they are: «Ver las 56 escenas, con las de vísperas y episodios».
   */
  protected readonly allLabel = computed(() => {
    if (this.all()) return this.copy.hideAll;
    const count = this.data()?.scenes ?? 0;
    const tally = this.tally();
    const outside = tally?.chapters ? tally.outside : [];
    if (count === 1) return this.copy.showOne;
    if (!outside.length) return fill(this.copy.showAll, { count: String(count) });
    return fill(this.copy.showAllWith, { count: String(count), kinds: spokenList(outside, es.roots.connections.and) });
  });
  /**
   * What the AI check looks at: the parts where one member is present and the other is not. It stays offered without an AI, because
   * presence-6 has the author press it then and read, calmly, how to connect one; it stands apart from the link to every scene.
   */
  protected readonly scope = computed<PresenceScope | null>(() => {
    const view = this.roots.view();
    return view ? { kind: 'relation', root: view.summary.id } : null;
  });
  protected readonly shown = computed(() => Boolean(this.roots.type()?.relation) && !this.roots.draft());

  /**
   * «38 escenas en 14 capítulos», in the unit the strip draws: the scenes in its chapters and how many chapters hold them, the dots
   * that are not grey. A work with no chapters says only its scenes.
   */
  private readonly tally = computed(() => {
    const data = this.data();
    if (!data) return null;
    return sceneTally(this.nodes(), data.parts.map((part) => ({ branchId: part.branchId, count: part.scenes.filter((scene) => !scene.setAside).length })), es.roots.connections.plan);
  });
  protected readonly summary = computed(() => {
    const data = this.data();
    const tally = this.tally();
    if (!data || !tally) return '';
    const scenes = (count: number): string => fill(count === 1 ? this.copy.sceneOne : this.copy.sceneMany, { count: String(count) });
    if (!tally.chapters) return fill(this.copy.ungrouped, { scenes: scenes(data.scenes) });
    return fill(this.copy.summary, { scenes: scenes(tally.inside), groups: String(tally.chapters), level: tally.chapters === 1 ? data.noun : data.plural });
  });
  /** One column for each episode of the strip, as the drawing spreads them over the page's width. */
  protected readonly columns = computed(() => `repeat(${Math.max(1, this.episodes().length)}, minmax(0, 1fr))`);

  /** A proposal was accepted: the scenes where the pair happens are read again. */
  protected reload(): void {
    this.report.reload();
  }

  /** How dark a dot of the strip is: 2 when the scenes there are all published, 1 for drafts, 0 for none. */
  protected level(state: Presence): number {
    return state === 'published' ? 2 : state === 'draft' ? 1 : 0;
  }

  protected failedText(): string {
    return this.failed() ? this.copy.said.failed : '';
  }

  /** What the author chose in a scene's menu is written in the scene's marker, and the scenes are read again. */
  protected async said(part: TogetherPart, scene: TogetherScene, choice: SaidChoice): Promise<void> {
    const workId = this.openWork.id();
    if (!workId) return;
    this.failed.set(false);
    try {
      await this.presence.say(workId, { branchId: part.branchId, scene: scene.number - 1 }, choice.member, choice.said);
      this.report.reload();
    } catch {
      this.failed.set(true);
    }
  }

  protected open(scene: TogetherScene): void {
    void this.work.openMentionBranch(scene.row);
  }

  /** The canon, with the lines of the pair's first person: the scenes of before, which the work keeps there and never lists as links. */
  protected openCanon(): void {
    const first = this.data()?.members[0];
    const view = this.roots.view();
    const who = first ?? view?.summary;
    if (who) void this.centre.goTo({ kind: 'view', view: 'canon', lines: { root: who.id, name: who.name } });
  }
}
