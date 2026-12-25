import { ChangeDetectionStrategy, Component, computed, inject, input, resource } from '@angular/core';
import { es, fill } from '../../copy/es';
import { Engine } from '../../engine/engine.service';
import { RootKept } from './root-kept';
import { rootHistory } from '../../rules/roots';
import { RootStore } from '../../state/root.store';
import { WorkStore } from '../../state/work.store';

/** A day in short Spanish (Diseño, «fechas cortas»): «14 dic», and «14 dic 2025» when it is not this year. */
function shortOf(day: Date, thisYear: number): string {
  const month = es.versions.shortMonths[day.getMonth()] ?? '';
  return day.getFullYear() === thisYear
    ? `${day.getDate()} ${month}`
    : fill(es.dates.withYear, { day: String(day.getDate()), month, year: String(day.getFullYear()) });
}

/**
 * «Historial» of a root: what its file's versions record. The links moved to the column of connections; a page without that column
 * (a relationship's) says its «Fuente» here.
 */
@Component({
  selector: 'vv-root-aside',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [RootKept],
  templateUrl: './root-aside.html',
  styleUrl: './root-aside.css',
})
export class RootAside {
  readonly rootId = input.required<string>();
  /** The root's own file and what it replaced, in words, when the page has no column of connections to say it. */
  readonly source = input<{ readonly file: string; readonly replaced: string | null } | null>(null);
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly roots = inject(RootStore);
  protected readonly copy = es.roots;
  private readonly versions = resource({
    params: () => {
      const work = this.work.work()?.id;
      return work ? { work, root: this.rootId() } : undefined;
    },
    loader: ({ params }) => this.engine.rootVersions(params.work, params.root).then((list) => list.versions),
  });
  /** The sections of the root that keep facts and are no field of its sheet («Citas guardadas»). */
  protected readonly sections = computed(() => {
    const fields = new Set((this.roots.view()?.fields ?? []).map((row) => row.field.label));
    const kept = this.roots.kept.hasValue() ? this.roots.kept.value() : [];
    return [...new Set(kept.map((fact) => fact.heading).filter((heading) => heading && !fields.has(heading)))];
  });
  protected readonly lines = computed(() => {
    const history = this.versions.hasValue() ? rootHistory(this.versions.value()) : null;
    const thisYear = new Date().getFullYear();
    const format = (day: Date): string => shortOf(day, thisYear);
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
}
