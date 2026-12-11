import { ChangeDetectionStrategy, Component, computed, inject, input, resource } from '@angular/core';
import { es, fill } from '../../copy/es';
import { Engine } from '../../engine/engine.service';
import { rootHistory, rootLinks } from '../../rules/roots';
import { RootStore } from '../../state/root.store';
import { WorkStore } from '../../state/work.store';

const SPAN = new Intl.DateTimeFormat('es', { day: 'numeric', month: 'long' });
const SPAN_YEAR = new Intl.DateTimeFormat('es', { day: 'numeric', month: 'long', year: 'numeric' });

/** «Enlaces» and «Historial» of Raiz.dc.html: the lines the map draws to the root, and what its file's versions record. */
@Component({
  selector: 'vv-root-aside',
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './root-aside.html',
  styleUrl: './root-aside.css',
})
export class RootAside {
  readonly rootId = input.required<string>();
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly roots = inject(RootStore);
  protected readonly copy = es.roots;
  private readonly map = resource({
    params: () => {
      const work = this.work.work()?.id;
      return work ? { work, root: this.rootId() } : undefined;
    },
    loader: ({ params }) => this.engine.workMap(params.work, null, null).then((view) => rootLinks(view, params.root)),
  });
  private readonly versions = resource({
    params: () => {
      const work = this.work.work()?.id;
      return work ? { work, root: this.rootId() } : undefined;
    },
    loader: ({ params }) => this.engine.rootVersions(params.work, params.root).then((list) => list.versions),
  });
  protected readonly links = computed(() => {
    const links = this.map.hasValue() ? this.map.value() : null;
    return links && (links.from.length || links.to.length) ? links : null;
  });
  protected readonly lines = computed(() => {
    const history = this.versions.hasValue() ? rootHistory(this.versions.value()) : null;
    const thisYear = new Date().getFullYear();
    const format = (day: Date): string => (day.getFullYear() === thisYear ? SPAN : SPAN_YEAR).format(day);
    const date = (seconds: number): string => format(new Date(seconds * 1000));
    // The day the author confirmed what the AI proposed, as the file's header says it («2026-11-21»).
    const verified = this.roots.view()?.verifiedAt?.match(/^(\d{4})-(\d{2})-(\d{2})/);
    const confirmed = verified ? [fill(this.copy.verifiedOn, { date: format(new Date(+verified[1], +verified[2] - 1, +verified[3])) })] : [];
    return [
      ...(history ? [fill(this.copy.createdOn, { date: date(history.created) })] : []),
      ...(history && history.changed !== null ? [fill(this.copy.changedOn, { date: date(history.changed) })] : []),
      ...confirmed,
    ];
  });

  protected open(event: Event, id: string): void {
    event.preventDefault();
    void this.work.openMentionRoot(id);
  }
}
