import { ChangeDetectionStrategy, Component, computed, inject, output, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { outsideTarget } from '../../rules/outside-files';
import { OutsideStore } from '../../state/outside.store';
import type { HealthFinding, PlaceKind } from '../../engine/bindings';
import { type HealthItem, healthItems } from '../../rules/health';
import { ConnectionsStore } from '../../state/connections.store';
import { DictationStore } from '../../state/dictation.store';
import { HealthStore } from '../../state/health.store';
import { MetricsStore } from '../../state/metrics.store';
import { WorkStore } from '../../state/work.store';
import { Engine } from '../../engine/engine.service';
import { ArchivedRootsProposal } from './archived-roots';
import { LinkRepair } from './link-repair';
import { Waits } from '../../shared/waits';

@Component({
  selector: 'vv-project-health',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, LinkRepair, ArchivedRootsProposal, Waits],
  templateUrl: './project-health.html',
  styleUrl: './project-health.css',
})
export class ProjectHealth {
  readonly openRoot = output<string>();
  /** A place the Settings window asked for: a part, a document or a note of the notebook. */
  readonly openPlace = output<{ kind: PlaceKind; id: string }>();
  private readonly store = inject(MetricsStore);
  private readonly live = inject(HealthStore);
  private readonly work = inject(WorkStore);
  private readonly connections = inject(ConnectionsStore);
  private readonly dictation = inject(DictationStore);
  private readonly engine = inject(Engine);
  private readonly outside = inject(OutsideStore);
  protected readonly copy = es.health;
  protected readonly open = signal(false);
  // The work's files first, then what the connections and the dictation model say.
  protected readonly findings = computed(() => this.store.health.hasValue() ? [...this.store.health.value(), ...(this.live.live.hasValue() ? this.live.live.value() : [])] : null);
  /** One row per distinct problem, said as Ajustes › Salud says it: a warning found twice is said once, and a root's broken
   *  links are one row. */
  protected readonly rows = computed(() => healthItems(this.findings() ?? [], this.work.work()?.title ?? ''));
  /** The alias whose roots are offered, after «Elegir»: which root keeps it. */
  protected readonly asking = signal<string | null>(null);
  /** Whether the group of the files whose links lead nowhere is unfolded. */
  protected readonly unfolded = signal(false);
  /** The rows as the popover lists them: a group, then its files when it is unfolded. */
  protected readonly shown = computed(() => this.rows().flatMap((item) => [
    { item, member: false },
    ...(item.members && this.unfolded() ? item.members.map((member) => ({ item: member, member: true })) : []),
  ]));
  protected readonly busy = signal(false);
  /** The bar names no count: health shows only when something asks to be put right, and says so in one phrase. */
  protected readonly label = this.copy.review;

  /** The button an item has, when it can be put right from here; a group's unfolds it. */
  protected actionOf(item: HealthItem): string | null {
    const copy = this.copy;
    if (item.members) return this.unfolded() ? copy.hide : copy.show;
    const finding = item.finding;
    const labels: Partial<Record<HealthFinding['kind'], string>> = {
      brokenLink: copy.repair, repeatedAlias: copy.choose, unreadable: copy.choose, aliasInName: copy.choose, connectionDown: copy.reconnect,
      dictationModelPartial: copy.download, indexStale: copy.rebuild, linksNowhere: copy.open, missingFile: copy.recover, missingCover: copy.open, oldKeys: copy.open, archivedRoots: copy.show,
    };
    if (finding.kind === 'linksNowhere' && !finding.opens) return copy.reveal;
    // A broken link the author can edit is repaired here; one she cannot (a table, a heading) only opens its root.
    if (finding.kind === 'brokenLink' && !item.repairable?.length) return copy.open;
    return labels[finding.kind] ?? null;
  }

  /** Whether an item's button opens something under it: a group, or the choices of an alias. */
  protected expands(item: HealthItem): boolean {
    return Boolean(item.members) || ASKS.includes(item.finding.kind) || this.repairs(item);
  }

  /** Whether the item's «Arreglar» asks which root the link should lead to. */
  protected repairs(item: HealthItem): boolean {
    return item.finding.kind === 'brokenLink' && Boolean(item.repairable?.length);
  }

  /** The proposal to bring the archive's notes in as roots, when its row is open. */
  protected archivedOf(item: HealthItem): { workId: string; archived: Extract<HealthFinding, { kind: 'archivedRoots' }>['archived'] } | null {
    const workId = this.work.work()?.id;
    const finding = item.finding;
    return workId && finding.kind === 'archivedRoots' && this.asking() === item.key ? { workId, archived: finding.archived } : null;
  }

  /** The proposal was brought in or declined: health is read again and the row goes. */
  protected archivedSettled(): void {
    this.asking.set(null);
    this.store.health.reload();
  }

  /** The workId and the link to repair, when the item's repair is open. */
  protected repairing(item: HealthItem): { workId: string; rootId: string; target: string } | null {
    const workId = this.work.work()?.id;
    const finding = item.finding;
    const target = item.repairable?.[0];
    if (!workId || finding.kind !== 'brokenLink' || !target || this.asking() !== item.key) return null;
    return { workId, rootId: finding.rootId, target };
  }

  /** The link was repaired: the checks are read again and the row goes. */
  protected repaired(): void {
    this.asking.set(null);
    this.store.health.reload();
  }

  protected isOpen(item: HealthItem): boolean {
    return item.members ? this.unfolded() : this.asking() === item.key;
  }

  /** What the author can choose for an alias: the root that keeps a repeated one, or to keep or drop one that is part of names. */
  protected choices(item: HealthItem): { label: string; run: () => void }[] {
    const finding = item.finding;
    const rows = this.copy.rows;
    if (finding.kind === 'repeatedAlias') {
      return finding.roots.map((root, at) => ({ label: this.keep(root), run: () => void this.keepAlias(finding.alias, finding.rootIds[at]) }));
    }
    if (finding.kind === 'unreadable') {
      return [
        { label: es.outsideFiles.reveal, run: () => void this.reveal(finding.place, finding.id) },
        { label: es.outsideFiles.useGood, run: () => void this.settle(() => this.outside.takeBack({ ...finding, change: 'unreadable' })) },
      ];
    }
    if (finding.kind !== 'aliasInName') return [];
    return [
      { label: fill(rows.aliasKeepHere, { root: finding.root }), run: () => void this.settle((work) => this.engine.keepAlias(work, finding.alias)) },
      { label: fill(rows.aliasDrop, { root: finding.root }), run: () => void this.settle((work) => this.engine.dropAlias(work, finding.alias)) },
    ];
  }

  /** What she chose is done through the engine (an alias stays or leaves its root, a text is again as it last was); then health is read again. */
  private async settle(choice: (workId: string) => Promise<unknown>): Promise<void> {
    const workId = this.work.work()?.id;
    if (!workId || this.busy()) return;
    this.busy.set(true);
    await choice(workId).catch(() => undefined);
    this.busy.set(false);
    this.asking.set(null);
    this.store.health.reload();
  }

  /** What an item's button does: a group unfolds, a place opens in the work and the popover closes; the rest is put right here. */
  protected act(row: HealthItem, details: HTMLElement): void {
    if (row.members) return this.unfolded.update((open) => !open);
    const finding = row.finding;
    switch (finding.kind) {
      case 'brokenLink':
        return this.repairOrOpen(row, finding.rootId, details);
      case 'linksNowhere':
        if (!finding.opens) return void this.reveal(finding.place, finding.id);
        details.hidePopover();
        return this.openPlace.emit({ kind: finding.place, id: finding.id });
      case 'oldKeys':
        details.hidePopover();
        return this.openPlace.emit({ kind: 'root', id: finding.rootId });
      case 'missingCover':
        details.hidePopover();
        return this.openPlace.emit({ kind: 'branch', id: finding.branchId });
      case 'connectionDown':
        details.hidePopover();
        return this.connections.open();
      default:
        if (ASKS.includes(finding.kind)) return this.asking.set(this.asking() === row.key ? null : row.key);
        return void this.fix(finding);
    }
  }

  /** A broken link the author can edit asks which root it should lead to; one she cannot opens its root. */
  private repairOrOpen(row: HealthItem, rootId: string, details: HTMLElement): void {
    if (this.repairs(row)) return this.asking.set(this.asking() === row.key ? null : row.key);
    details.hidePopover();
    this.openRoot.emit(rootId);
  }

  /** A file the window cannot show is shown in the Finder: the engine finds it in the tree, no path is built here. */
  private async reveal(place: PlaceKind, id: string): Promise<void> {
    const workId = this.work.work()?.id;
    if (!workId) return;
    await this.engine.revealInFinder(outsideTarget({ place, id }, workId)).catch(() => undefined);
  }

  /** The fixes made here: the download goes on, a missing document comes back, the tree is read again. */
  private async fix(finding: HealthFinding): Promise<void> {
    if (finding.kind === 'dictationModelPartial') this.dictation.download();
    else if (finding.kind === 'missingFile') await this.recover(finding.path);
    else if (finding.kind === 'indexStale') await this.rebuild();
  }

  /** A document the tree misses comes back from the versions. */
  private async recover(path: string): Promise<void> {
    const id = this.work.work()?.id;
    if (id) await this.engine.recoverFile(id, path).catch(() => undefined);
    this.store.health.reload();
  }

  private async rebuild(): Promise<void> {
    const id = this.work.work()?.id;
    if (id) await this.engine.rebuildIndex(id).catch(() => undefined);
    this.store.health.reload();
  }

  /** «Dejarlo en Aida Barnes»: the root that keeps the alias. */
  protected keep(root: string): string {
    return fill(this.copy.rows.aliasKeep, { root });
  }

  /** The chosen root keeps the alias and the others let it go, through the engine; then health is read again. */
  protected async keepAlias(alias: string, rootId: string | undefined): Promise<void> {
    const workId = this.work.work()?.id;
    if (!workId || !rootId || this.busy()) return;
    this.busy.set(true);
    await this.engine.resolveAlias(workId, alias, rootId).catch(() => undefined);
    this.busy.set(false);
    this.asking.set(null);
    this.store.health.reload();
  }
}
/** The findings whose button opens what she can choose. */
const ASKS: readonly HealthFinding['kind'][] = ['repeatedAlias', 'aliasInName', 'archivedRoots', 'unreadable'];

