import { ChangeDetectionStrategy, Component, computed, effect, inject, output, signal, untracked } from '@angular/core';
import { KiButton, KiList, KiListItem, KiStatus } from '@kimen/angular';
import { es } from '../../copy/es';
import type { ArchivedRoots, ClaudeStatus, CodexStatus, HealthFinding, LinkFile } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { ArchivedRootsProposal, LinkRepair } from '../story';
import { type HealthItem, healthItems } from '../../rules/story/health';
import { type Offer, type Remedy, type Way, offerOf } from '../../rules/story/health-offers';
import { outsideTarget } from '../../rules/writing/outside-files';
import { DictationStore } from '../../state/language/dictation.store';
import { HealthStore } from '../../state/story/health.store';
import { HealthRemedies } from '../../state/story/health-remedies.store';

interface Action {
  label: string;
  run: () => Promise<void> | void;
}

interface Check {
  key: string;
  tone: 'warning' | 'success' | 'neutral';
  title: string;
  detail: string;
  action?: Action;
  /** The roots a repeated alias can stay in: the row asks which, then fixes it. */
  choices?: Action[];
  /** A broken link the author can point at another root: the row asks which, shows the exact text, then repairs it. */
  repair?: { workId: string; rootId: string; target: string };
  /** The archive's notes the kit has a type for: the row opens the proposal to bring them in as roots. */
  archived?: { workId: string; archived: ArchivedRoots };
  /** A group's rows, which unfold under it; and whether this row is one of them. */
  members?: Check[];
  member?: boolean;
}

/** What the trees' files say: the rows of their problems, and whether the roots and the links are all well. */
interface Trees {
  rows: Check[];
  malformed: boolean;
  links: boolean;
}

/**
 * «Salud del proyecto» of Ajustes.dc.html: the checks of every tree in the space, without AI, said item by item as the status
 * bar's popover says them for its tree (the same rule makes both). They only tell, and never keep anyone from writing. A
 * finding that can be put right has its button.
 */
@Component({
  selector: 'vv-health-settings',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiList, KiListItem, KiStatus, LinkRepair, ArchivedRootsProposal],
  templateUrl: './health-settings.html',
  styleUrl: './health-settings.css',
})
export class HealthSettings {
  private readonly engine = inject(Engine);
  private readonly remedies = inject(HealthRemedies);
  private readonly health = inject(HealthStore);
  private readonly dictation = inject(DictationStore);
  protected readonly copy = es.settings;
  protected readonly health_ = es.health;
  protected readonly rows = es.health.rows;
  /** Asks the Settings window to show Connections. */
  readonly connect = output();
  private readonly changed = signal(0);
  /** The key of the row that is asking which root keeps an alias. */
  protected readonly asking = signal<string | null>(null);
  protected readonly notice = signal<string | null>(null);
  /** What the trees' files say, read once and again after a fix, kept while the next reading runs so the list never blinks. */
  private readonly trees = signal<Trees | null>(null);
  protected readonly failed = signal(false);
  /** The rows now: the trees' problems (a quiet «checking» row until they are read), then what is well, the connections and
   *  the dictation, which change on their own and never wait for the trees. */
  protected readonly rowsNow = computed<Check[]>(() => {
    const trees = this.trees();
    const live = this.health.live.hasValue() ? this.health.live.value() : null;
    const unfolded = this.unfolded();
    const shown = (trees?.rows ?? []).flatMap((row) => [row, ...(row.members && unfolded.includes(row.key) ? row.members : [])]);
    const files: Check[] = trees ? [...shown, ...this.wellRows(trees)] : [this.treesRow()];
    return [
      ...files,
      ...this.connectionRows(this.health.services(), live),
      ...this.dictationRows(this.dictation.model(), live),
    ];
  });
  private reading = 0;
  /** The groups the author unfolded. */
  private readonly unfolded = signal<readonly string[]>([]);

  constructor() {
    void this.health.look(true);
    effect(() => {
      this.changed();
      untracked(() => void this.read());
    });
  }

  /** Reads what every tree's files say, every tree at once, and the links of the space's own files. */
  private async read(): Promise<void> {
    const turn = ++this.reading;
    try {
      const trees = await this.files();
      if (turn !== this.reading) return;
      this.trees.set(trees);
      this.failed.set(false);
    } catch {
      if (turn === this.reading) this.failed.set(true);
    }
  }

  private async files(): Promise<Trees> {
    const status = await this.engine.spaceStatus();
    const works = status.kind === 'space' ? status.works.filter((candidate) => !candidate.missing) : [];
    const [found, space] = await Promise.all([
      Promise.all(works.map((work) => this.engine.projectHealth(work.id).catch((): HealthFinding[] => []))),
      this.engine.brokenLinks().catch((): LinkFile[] => []),
    ]);
    const outside = space.filter((file) => file.workId === null);
    const rows = [
      ...works.flatMap((work, at) => healthItems(found[at] ?? [], work.title).map((item) => this.treeRow(work.id, item))),
      ...healthItems(outside.map(asFinding), null).map((item) => (item.members
        ? this.groupRow({ key: `space:${item.key}`, tone: 'warning', title: item.title, detail: item.text },
          item.members.map((member) => ({ ...this.spaceRow(member), member: true })))
        : this.spaceRow(item))),
    ];
    const all = found.flat();
    return {
      rows,
      malformed: all.some((finding) => finding.kind === 'malformedRoot'),
      links: outside.length > 0 || all.some((finding) => finding.kind === 'brokenLink' || finding.kind === 'linksNowhere'),
    };
  }

  /** The trees' row while they are read, or when they could not be. */
  private treesRow(): Check {
    return this.failed()
      ? { key: 'trees', tone: 'warning', title: this.health_.failedDetails, detail: '' }
      : { key: 'trees', tone: 'neutral', title: this.copy.healthChecking, detail: '' };
  }

  /** What is well, said once the trees are read: the roots, and the links. */
  private wellRows(trees: Trees): Check[] {
    const rows = this.rows;
    return [
      ...(trees.malformed ? [] : [{ key: 'roots', tone: 'success' as const, title: rows.rootsOk, detail: rows.rootsOkDetail }]),
      ...(trees.links ? [] : [{ key: 'links', tone: 'success' as const, title: rows.linksOk, detail: rows.linksOkDetail }]),
    ];
  }

  /** A problem of one tree, with the button that puts it right; a group's button unfolds its rows. */
  private treeRow(workId: string, item: HealthItem): Check {
    const row: Check = { key: `${workId}:${item.key}`, tone: 'warning', title: item.title, detail: item.text };
    if (item.members) return this.groupRow(row, item.members.map((member) => ({ ...this.treeRow(workId, member), member: true })));
    const offer = offerOf(item);
    return offer ? { ...row, ...this.offered(workId, row.key, offer) } : row;
  }

  /** The button of a problem's row, and what it opens under the row. */
  private offered(workId: string, key: string, offer: Offer): Partial<Check> {
    const { label } = offer;
    const opens = { label, run: () => this.asking.update((open) => (open === key ? null : key)) };
    if ('way' in offer) return { action: { label, run: () => this.go(workId, offer.way) } };
    if ('remedy' in offer) return { action: this.action(workId, label, offer.remedy) };
    if ('repair' in offer) return { action: opens, repair: { workId, ...offer.repair } };
    if ('archived' in offer) return { action: opens, archived: { workId, archived: offer.archived } };
    const choices = offer.choices.map((choice) => this.action(workId, choice.label, choice.remedy));
    return { action: { label, run: () => this.asking.set(key) }, choices };
  }

  private action(workId: string, label: string, remedy: Remedy): Action {
    // Showing a file changes nothing: the checks are not read again after it.
    if (remedy.kind === 'reveal') return { label, run: () => this.engine.revealInFinder(outsideTarget(remedy, workId)) };
    return { label, run: () => this.fix(() => this.remedies.run(workId, remedy)) };
  }

  private go(workId: string, way: Way): Promise<void> | void {
    if (way.kind === 'connect') return this.connect.emit();
    return this.engine.showPlaceInMain(workId, way.place, way.id);
  }

  /** A group of rows: its button unfolds them under it, or folds them again. */
  private groupRow(row: Check, members: Check[]): Check {
    const toggle = (): void => this.unfolded.update((keys) => (keys.includes(row.key) ? keys.filter((key) => key !== row.key) : [...keys, row.key]));
    return { ...row, members, action: { label: this.health_.show, run: toggle } };
  }

  /** A group's button says what it does now. */
  protected label(row: Check): string {
    if (!row.members || !row.action) return row.action?.label ?? '';
    return this.unfolded().includes(row.key) ? this.health_.hide : this.health_.show;
  }

  /** A file of the space's own, outside its trees, whose links lead nowhere: it opens in the program the Mac assigns. */
  private spaceRow(item: HealthItem): Check {
    const id = item.finding.kind === 'linksNowhere' ? item.finding.id : item.key;
    return {
      key: `space:${item.key}`, tone: 'warning', title: item.title, detail: item.text,
      action: { label: this.health_.open, run: () => this.engine.openInDefaultApp({ kind: 'file', path: id }) },
    };
  }

  private connectionRows(services: { claude: ClaudeStatus; codex: CodexStatus } | null, live: HealthFinding[] | null): Check[] {
    const down = this.of(live, 'connectionDown');
    if (down.length > 0) {
      return healthItems(down, null).map((item) => ({
        key: `connection:${item.key}`, tone: 'warning', title: item.title, detail: this.rows.connectionDownDetail,
        action: { label: this.health_.reconnect, run: () => this.connect.emit() },
      }));
    }
    if (!services) return [{ key: 'connections', tone: 'neutral', title: this.rows.connections, detail: this.copy.healthChecking }];
    const answering: string[] = [];
    if (services.claude.kind === 'connected') answering.push(this.rows.claudeAnswers);
    if (services.codex.kind === 'connected') answering.push(this.rows.codexValid);
    return [{
      key: 'connections',
      tone: answering.length > 0 ? 'success' : 'neutral',
      title: this.rows.connections,
      detail: answering.length > 0 ? `${answering.join(' · ')}.` : this.rows.connectionsNone,
    }];
  }

  /** The dictation model: a download that stopped is a problem; otherwise the model as it is. */
  private dictationRows(model: ReturnType<DictationStore['model']>, live: HealthFinding[] | null): Check[] {
    if (this.of(live, 'dictationModelPartial').length > 0) {
      return [{
        key: 'dictation', tone: 'warning', title: this.rows.dictationPartial, detail: this.rows.dictationPartialDetail,
        action: { label: this.health_.download, run: () => this.dictation.download() },
      }];
    }
    const absent = model?.kind === 'absent';
    return [{
      key: 'dictation',
      tone: model?.kind === 'ready' ? 'success' : 'neutral',
      title: this.rows.dictation,
      detail: this.modelWords(model?.kind),
      action: absent ? { label: this.health_.download, run: () => this.dictation.download() } : undefined,
    }];
  }

  private of(live: HealthFinding[] | null, kind: HealthFinding['kind']): HealthFinding[] {
    return (live ?? []).filter((finding) => finding.kind === kind);
  }

  private modelWords(kind: string | undefined): string {
    if (kind === 'absent') return this.rows.dictationAbsent;
    return kind === 'downloading' || kind === 'partial' ? this.rows.dictationArriving : this.rows.dictationOk;
  }

  /** Runs a fix, and reads the checks again whether it worked or not. A fix that fails changes nothing. */
  private async fix(run: () => Promise<boolean>): Promise<void> {
    this.notice.set(null);
    this.asking.set(null);
    if (!await run()) this.notice.set(this.rows.fixFailed);
    this.changed.update((count) => count + 1);
  }

  protected async act(action: Action): Promise<void> {
    this.notice.set(null);
    try {
      await action.run();
    } catch {
      this.notice.set(this.rows.fixFailed);
    }
  }

  protected rowAsks(row: Check): boolean {
    return this.asking() === row.key;
  }

  /** The link was repaired: the checks are read again, and the row is gone. */
  protected repaired(): void {
    this.asking.set(null);
    this.changed.update((count) => count + 1);
  }
}

/** A file of the space with links that lead nowhere, as Salud's finding of it. */
function asFinding(file: LinkFile): HealthFinding {
  // A file of the space opens in the program the Mac assigns to it (see `spaceRow`).
  return { kind: 'linksNowhere', place: file.kind, id: file.id, title: file.title, links: file.problems.length, opens: true };
}
