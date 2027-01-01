import { ChangeDetectionStrategy, Component, computed, inject, input, output, resource } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { agree, es, fill } from '../../../copy/es';
import type { MapGroup, MapView } from '../../../engine/bindings';
import { Engine } from '../../../engine/engine.service';
import { chapterKnowledge, type ChapterFact } from '../../../rules/story/chapter-knows';
import { Wait } from '../../../shared/wait';
import { OpenWorkStore } from '../../../state/tree/open-work.store';

/** «Qué sabe cada personaje» (MapaCapitulo): beside the map of a chapter, what each one drawn knows when it ends. */
@Component({
  selector: 'vv-map-chapter-knows',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton, Wait],
  templateUrl: './chapter-knows.html',
  styleUrl: './chapter-knows.css',
})
export class MapChapterKnows {
  readonly workId = input.required<string>();
  readonly view = input.required<MapView>();
  readonly chapter = input.required<MapGroup>();
  /** How many times the map has read again: what is known is read again with it. */
  readonly revision = input(0);
  readonly closed = output<void>();
  private readonly engine = inject(Engine);
  private readonly openWork = inject(OpenWorkStore);
  protected readonly copy = es.maps.chapterKnows;
  protected readonly close = es.maps.close;
  protected readonly table = resource({
    params: () => ({ work: this.workId(), chapter: this.chapter().id, revision: this.revision() }),
    loader: ({ params }) => this.engine.whoKnows(params.work, params.chapter, true),
  });
  protected readonly title = computed(() => {
    const kind = this.view().types.find((type) => type.relationMember);
    return fill(this.copy.title, { type: (kind?.label ?? '').toLocaleLowerCase('es') });
  });
  private readonly together = computed(() => this.openWork.work()?.installments === false);
  protected readonly until = computed(() => fill(this.together() ? this.copy.untilTogether : this.copy.until, { scope: this.chapter().label }));
  protected readonly only = computed(() => this.ofLevel(this.copy.only));
  protected readonly nothing = computed(() => this.ofLevel(this.copy.nothing));
  protected readonly people = computed(() => {
    const table = this.table.hasValue() ? this.table.value() : null;
    return table ? chapterKnowledge(this.view().nodes, table, (part) => this.inside(part)) : null;
  });

  protected says(fact: ChapterFact): string {
    const said = fill(this.copy[fact.state], { secret: fact.secret, since: fact.since ?? es.whoKnows.always });
    const part = this.openWork.work()?.types.find((type) => type.publishable)?.gender ?? 'feminine';
    return fact.draft && fact.state !== 'unaware' ? `${said} ${(this.together() ? this.copy.draftTogether : this.copy.draft)[part]}` : said;
  }

  private ofLevel(words: { readonly masculine: string; readonly feminine: string }): string {
    const level = this.view().groupLevel;
    return level ? fill(agree(words, level.gender), { level: level.noun }) : '';
  }

  /** Whether a part is in the chapter, however deep. */
  private inside(part: string): boolean {
    const nodes = new Map((this.openWork.work()?.nodes ?? []).map((node) => [node.id, node.parentId] as const));
    for (let id: string | null | undefined = part; id; id = nodes.get(id)) if (id === this.chapter().id) return true;
    return false;
  }
}
