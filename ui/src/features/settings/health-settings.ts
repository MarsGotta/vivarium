import { ChangeDetectionStrategy, Component, effect, inject, output, signal, untracked } from '@angular/core';
import { KiButton, KiList, KiListItem, KiStatus } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { ClaudeStatus, CodexStatus, HealthFinding } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { type Group, linkGroups, retiredGroups } from '../../rules/continuity';
import { rowOfFinding } from '../../rules/health';
import { DictationStore } from '../../state/dictation.store';
import { HealthStore } from '../../state/health.store';
import { HealthGroups } from './health-groups';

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
}

/**
 * «Salud del proyecto» of Ajustes.dc.html: the checks of every tree in the space, without AI. They
 * only tell, and never keep anyone from writing. A finding that can be put right has its button.
 */
@Component({
  selector: 'vv-health-settings',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiList, KiListItem, KiStatus, HealthGroups],
  templateUrl: './health-settings.html',
  styleUrl: './health-settings.css',
})
export class HealthSettings {
  private readonly engine = inject(Engine);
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
  /** The rows now, kept while the next ones are read, so that the list never blinks. Null until the first reading. */
  protected readonly rowsNow = signal<Check[] | null>(null);
  protected readonly failed = signal(false);
  /** The texts that still tell what the author changed, and the files with links that lead nowhere. */
  protected readonly retired = signal<Group[]>([]);
  protected readonly links = signal<Group[]>([]);
  private reading = 0;

  constructor() {
    void this.health.look(true);
    effect(() => {
      this.changed();
      const services = this.health.services();
      const live = this.health.live.hasValue() ? this.health.live.value() : null;
      const model = this.dictation.model();
      untracked(() => void this.read(services, live, model));
    });
  }

  private async read(
    services: { claude: ClaudeStatus; codex: CodexStatus } | null,
    live: HealthFinding[] | null,
    model: ReturnType<DictationStore['model']>,
  ): Promise<void> {
    const turn = ++this.reading;
    try {
      const [rows, found] = await Promise.all([this.load(services, live, model), this.continuity()]);
      if (turn !== this.reading) return;
      this.rowsNow.set([...rows, ...this.continuityRows(found.retired.length, found.links.length)]);
      this.retired.set(found.retired);
      this.links.set(found.links);
      this.failed.set(false);
    } catch {
      if (turn === this.reading) this.failed.set(true);
    }
  }

  /** The retired phrases of every work and the broken links of the space, listed below the rows. */
  private async continuity(): Promise<{ retired: Group[]; links: Group[] }> {
    const status = await this.engine.spaceStatus();
    const works = status.kind === 'space' ? status.works.filter((candidate) => !candidate.missing) : [];
    const retired: Group[] = [];
    for (const work of works) {
      const places = await this.engine.retiredEverywhere(work.id).catch(() => []);
      retired.push(...retiredGroups(work.id, work.title, places, works.length > 1));
    }
    return { retired, links: linkGroups(await this.engine.brokenLinks().catch(() => [])) };
  }

  private continuityRows(retired: number, links: number): Check[] {
    const rows = this.rows;
    const found = (count: number, one: string, many: string): string => count === 1 ? one : fill(many, { count: String(count) });
    return [
      retired === 0
        ? { key: 'retired', tone: 'success', title: rows.retiredOk, detail: rows.retiredOkDetail }
        : { key: 'retired', tone: 'warning', title: found(retired, rows.retiredOne, rows.retiredMany), detail: rows.retiredDetail },
      links === 0
        ? { key: 'links', tone: 'success', title: rows.linksOk, detail: rows.linksOkDetail }
        : { key: 'links', tone: 'warning', title: found(links, rows.linksOne, rows.linksMany), detail: rows.linksDetail },
    ];
  }

  protected async open(group: Group): Promise<void> {
    await this.act({
      label: this.health_.open,
      run: () => group.workId
        ? this.engine.showPlaceInMain(group.workId, group.kind, group.id)
        : this.engine.openInDefaultApp({ kind: 'file', path: group.id }),
    });
  }

  private async load(
    services: { claude: ClaudeStatus; codex: CodexStatus } | null,
    live: HealthFinding[] | null,
    model: ReturnType<DictationStore['model']>,
  ): Promise<Check[]> {
    const status = await this.engine.spaceStatus();
    const rows: Check[] = [];
    let malformed = 0;
    if (status.kind === 'space') {
      for (const work of status.works.filter((candidate) => !candidate.missing)) {
        // Only the open work can be asked: the others have nothing to say until they are open.
        const found = await this.engine.projectHealth(work.id).catch((): HealthFinding[] => []);
        for (const [index, finding] of found.entries()) {
          if (finding.kind === 'malformedRoot') malformed += 1;
          rows.push(this.fileRow(work.id, work.title, finding, index));
        }
      }
    }
    if (malformed === 0) rows.push({ key: 'roots', tone: 'success', title: this.rows.rootsOk, detail: this.rows.rootsOkDetail });
    rows.push(...this.connectionRows(services, live));
    rows.push(...this.dictationRows(model, live));
    return rows;
  }

  private fileRow(workId: string, workTitle: string, finding: HealthFinding, index: number): Check {
    const { title, detail } = rowOfFinding(finding);
    const row: Check = { key: `${workId}:${index}`, tone: 'warning', title, detail: fill(this.copy.healthOf, { title: workTitle, finding: detail }) };
    switch (finding.kind) {
      case 'brokenLink':
        if (finding.editable) {
          row.action = { label: this.health_.repair, run: () => this.engine.showRootInMain(workId, finding.rootId) };
        }
        break;
      case 'repeatedAlias':
        row.action = { label: this.health_.choose, run: () => this.asking.set(row.key) };
        row.choices = finding.rootIds.map((rootId, at) => ({
          label: fill(this.rows.aliasKeep, { root: finding.roots[at] ?? rootId }),
          run: () => this.fix(() => this.engine.resolveAlias(workId, finding.alias, rootId)),
        }));
        break;
      case 'missingFile':
        row.action = { label: this.health_.recover, run: () => this.fix(() => this.engine.recoverFile(workId, finding.path)) };
        break;
      case 'indexStale':
        row.action = { label: this.health_.rebuild, run: () => this.fix(() => this.engine.rebuildIndex(workId)) };
        break;
      default:
        break;
    }
    return row;
  }

  private connectionRows(services: { claude: ClaudeStatus; codex: CodexStatus } | null, live: HealthFinding[] | null): Check[] {
    const down = this.of(live, 'connectionDown');
    if (down.length > 0) {
      return down.map((finding, index) => ({
        key: `connection:${index}`,
        tone: 'warning',
        ...rowOfFinding(finding),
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
      detail: answering.length > 0 ? answering.join(' · ') : this.rows.connectionsNone,
    }];
  }

  private dictationRows(model: ReturnType<DictationStore['model']>, live: HealthFinding[] | null): Check[] {
    const stopped = this.of(live, 'dictationModelPartial');
    if (stopped.length > 0) {
      return stopped.map((finding, index) => ({
        key: `dictation:${index}`,
        tone: 'warning',
        ...rowOfFinding(finding),
        action: { label: this.health_.download, run: () => this.dictation.download() },
      }));
    }
    const absent = model?.kind === 'absent';
    return [{
      key: 'dictation',
      tone: model?.kind === 'ready' ? 'success' : 'neutral',
      title: this.rows.dictationIndex,
      detail: `${this.modelWords(model?.kind)} · ${this.rows.indexOk}`,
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
  private async fix(run: () => Promise<void>): Promise<void> {
    this.notice.set(null);
    this.asking.set(null);
    try {
      await run();
    } catch {
      this.notice.set(this.rows.fixFailed);
    }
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
}
