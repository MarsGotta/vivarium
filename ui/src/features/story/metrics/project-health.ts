import { ChangeDetectionStrategy, Component, computed, inject, output, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { ArchivedRoots, PlaceKind } from '../../../engine/bindings';
import { type HealthItem, healthItems } from '../../../rules/story/health';
import { type Offer, type Remedy, type Way, offerOf } from '../../../rules/story/health-offers';
import { HealthRemedies } from '../../../state/story/health-remedies.store';
import { ConnectionsStore } from '../../../state/team/connections.store';
import { HealthStore } from '../../../state/story/health.store';
import { MetricsStore } from '../../../state/story/metrics.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { ArchivedRootsProposal } from './archived-roots';
import { LinkRepair } from './link-repair';
import { Waits } from '../../../shared/waits';
import { HEALTH_POPOVER } from '../../../shared/health-popover';

@Component({
  selector: 'vv-project-health',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, LinkRepair, ArchivedRootsProposal, Waits],
  templateUrl: './project-health.html',
  styleUrl: './project-health.css',
})
export class ProjectHealth {
  protected readonly popover = HEALTH_POPOVER;
  /** A place a finding leads to: a part, a root, a document or a note of the notebook. */
  readonly openPlace = output<{ kind: PlaceKind; id: string }>();
  private readonly store = inject(MetricsStore);
  private readonly live = inject(HealthStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly connections = inject(ConnectionsStore);
  private readonly remedies = inject(HealthRemedies);
  protected readonly copy = es.health;
  protected readonly open = signal(false);
  // The work's files first, then what the connections and the dictation model say.
  protected readonly findings = computed(() => this.store.health.hasValue() ? [...this.store.health.value(), ...(this.live.live.hasValue() ? this.live.live.value() : [])] : null);
  /** One row per distinct problem, said as Ajustes › Salud says it: a warning found twice is said once, and a root's broken
   *  links are one row. */
  protected readonly rows = computed(() => healthItems(this.findings() ?? [], this.openWork.work()?.title ?? ''));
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
  /** Whether what she last chose here could not be done: the row stays, and she is told. */
  protected readonly failed = signal(false);
  /** The bar names no count: health shows only when something asks to be put right, and says so in one phrase. */
  protected readonly label = this.copy.review;

  /** The button an item has, when it can be put right from here; a group's unfolds it. */
  protected actionOf(item: HealthItem): string | null {
    if (item.members) return this.unfolded() ? this.copy.hide : this.copy.show;
    return offerOf(item)?.label ?? null;
  }

  /** Whether an item's button opens something under it: a group, or what she chooses from. */
  protected expands(item: HealthItem): boolean {
    const offer = offerOf(item);
    return Boolean(item.members) || (offer !== null && asks(offer));
  }

  /** The proposal to bring the archive's notes in as roots, when its row is open. */
  protected archivedOf(item: HealthItem): { workId: string; archived: ArchivedRoots } | null {
    const [workId, offer] = [this.openWork.id(), offerOf(item)];
    return workId && offer && 'archived' in offer && this.asking() === item.key ? { workId, archived: offer.archived } : null;
  }

  /** The proposal was brought in or declined: health is read again and the row goes. */
  protected archivedSettled(): void {
    this.asking.set(null);
    this.written();
  }

  /** The workId and the link to repair, when the item's repair is open. */
  protected repairing(item: HealthItem): { workId: string; rootId: string; target: string } | null {
    const [workId, offer] = [this.openWork.id(), offerOf(item)];
    return workId && offer && 'repair' in offer && this.asking() === item.key ? { workId, ...offer.repair } : null;
  }

  /** The link was repaired: the checks are read again and the row goes. */
  protected repaired(): void {
    this.asking.set(null);
    this.written();
  }

  protected isOpen(item: HealthItem): boolean {
    return item.members ? this.unfolded() : this.asking() === item.key;
  }

  /** What the author can choose for a problem with more than one way out. */
  protected choices(item: HealthItem): { label: string; run: () => void }[] {
    const offer = offerOf(item);
    return offer && 'choices' in offer ? offer.choices.map(({ label, remedy }) => ({ label, run: () => void this.choose(remedy) })) : [];
  }

  /** What she chose is done through the engine (an alias stays or leaves its root, a text is again as it last was); then health is read again. */
  private async choose(remedy: Remedy): Promise<void> {
    // Showing a file changes nothing: her choices stay open.
    if (remedy.kind === 'reveal') return this.reveal(remedy);
    const workId = this.openWork.id();
    if (!workId || this.busy()) return;
    this.busy.set(true);
    await this.put(workId, remedy);
    this.busy.set(false);
    this.asking.set(null);
  }

  /** Does what she chose, says when it could not be done, and reads health again. */
  private async put(workId: string, remedy: Remedy): Promise<void> {
    this.failed.set(false);
    if (!await this.remedies.run(workId, remedy)) this.failed.set(true);
    this.written();
  }

  private written(): void {
    this.store.health.reload();
  }

  /** What an item's button does: a group unfolds, a place opens in the work and the popover closes; the rest is put right here. */
  protected act(row: HealthItem, details: HTMLElement): void {
    if (row.members) return this.unfolded.update((open) => !open);
    const offer = offerOf(row);
    if (!offer) return;
    if ('way' in offer) return this.go(offer.way, details);
    if ('remedy' in offer) return void this.fix(offer.remedy);
    this.asking.set(this.asking() === row.key ? null : row.key);
  }

  private go(way: Way, details: HTMLElement): void {
    details.hidePopover();
    if (way.kind === 'connect') return this.connections.open();
    this.openPlace.emit({ kind: way.place, id: way.id });
  }

  /** The fixes of one button: the download goes on, a missing document comes back, the tree is read again. */
  private async fix(remedy: Remedy): Promise<void> {
    if (remedy.kind === 'reveal') return this.reveal(remedy);
    const workId = this.openWork.id();
    if (!workId) return;
    if (remedy.kind === 'download') await this.remedies.run(workId, remedy);
    else await this.put(workId, remedy);
  }

  /** A file the window cannot show is shown in the Finder: the engine finds it in the tree, no path is built here. */
  private async reveal(remedy: Remedy): Promise<void> {
    const workId = this.openWork.id();
    if (!workId) return;
    this.failed.set(false);
    if (!await this.remedies.run(workId, remedy)) this.failed.set(true);
  }
}

/** Whether the button opens under its row what she chooses from. */
const asks = (offer: Offer): boolean => 'choices' in offer || 'repair' in offer || 'archived' in offer;

