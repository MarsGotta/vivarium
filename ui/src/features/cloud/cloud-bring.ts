import { ChangeDetectionStrategy, Component, DestroyRef, computed, effect, inject, output, signal } from '@angular/core';
import { KiAlert, KiButton, KiIcon, KiInput } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { CloudFound, CloudOutcome, CloudProgress, CloudRefusal, GithubCopy } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { whenWords } from '../../rules/cloud/cloud';
import { listenTo } from '../../rules/listen-to';
import { CloudGithubStore } from '../../state/cloud/cloud-github.store';
import { CloudStore } from '../../state/cloud/cloud.store';
import { SpaceStore } from '../../state/library/space.store';
import { CloudBringGithub } from './cloud-bring-github';
import { CloudArriving } from './cloud-arriving';
import { CloudNoEntry } from './cloud-no-entry';
import { CloudProgressBar } from './cloud-progress-bar';

/** Where a download that was cut goes on from: what she gave, never the key, which the engine keeps in the Keychain. */
const KEPT = 'vivarium.cloud.bringing';
const AGAIN_MS = 30_000;

interface Kept { readonly address: string; readonly user: string; readonly folder: string; readonly github: boolean }

type Step = 'choose' | 'found' | 'bringing';

function read(): Kept | null {
  try {
    const kept = JSON.parse(localStorage.getItem(KEPT) ?? 'null') as Partial<Kept> | null;
    return kept && typeof kept.address === 'string' && typeof kept.folder === 'string' ? { address: kept.address, folder: kept.folder, user: kept.user ?? '', github: kept.github === true } : null;
  } catch {
    return null;
  }
}

/** «Traer mi espacio», in the Welcome: where the copy is, what it holds, where it goes and how far it has come. */
@Component({
  selector: 'vv-cloud-bring',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [CloudBringGithub, CloudArriving, CloudNoEntry, CloudProgressBar, KiAlert, KiButton, KiIcon, KiInput],
  templateUrl: './cloud-bring.html',
  styleUrls: ['../../styles/wizard.css', './cloud-bring.css'],
})
export class CloudBring {
  readonly back = output();
  private readonly engine = inject(Engine);
  private readonly cloud = inject(CloudStore);
  private readonly space = inject(SpaceStore);
  protected readonly copy = es.cloud.bring;
  private readonly labels = es.cloud;
  protected readonly step = signal<Step>('choose');
  protected readonly github = inject(CloudGithubStore);
  /** She chose another address over GitHub. */
  private readonly elsewhere = signal(false);
  protected readonly atGithub = computed(() => this.github.available() && !this.elsewhere());
  protected readonly copies = signal<readonly GithubCopy[]>([]);
  protected readonly githubWords = es.cloud.github;
  protected readonly other = es.cloud.connectFlow.other;
  protected readonly foundTitle = computed(() => (this.atGithub() ? es.cloud.github.copies : es.cloud.bring.found));
  protected readonly shownCopies = computed(() => (this.atGithub() ? this.copies() : []));
  protected readonly account = computed(() => {
    const state = this.github.signIn();
    return state.type === 'signedIn' ? fill(es.cloud.github.as, { login: state.login }) : '';
  });
  protected readonly address = signal('');
  protected readonly user = signal('');
  protected readonly key = signal('');
  protected readonly folder = signal('');
  protected readonly busy = signal(false);
  protected readonly refusal = signal<CloudRefusal['type'] | null>(null);
  private readonly found = signal<CloudFound | null>(null);
  private readonly cutAt = signal<CloudProgress | null>(null);
  protected readonly done = signal(false);
  private again: ReturnType<typeof setTimeout> | null = null;

  protected readonly fields = this.labels.connectFlow;
  protected readonly refusalWords = computed(() => {
    const words = this.labels.refusal;
    switch (this.refusal()) {
      case null:
      case 'cut': return null;
      case 'badAddress': return words.badAddress;
      case 'offline': return words.offline;
      case 'noCopy': return words.noCopy;
      case 'noRoom': return words.noRoom;
      case 'folderTaken': return words.folderTaken;
      case 'tooDeep': return words.tooDeep;
      case 'inICloud': return this.labels.state.icloud;
      default: return words.noEntry;
    }
  });
  protected readonly holds = computed(() => {
    const found = this.found();
    if (!found) return '';
    const from = found.device ? fill(this.labels.existing.from, { device: found.device }) : '';
    const values = { count: String(found.trees), when: whenWords(found.at, this.cloud.now()), from };
    return fill(found.trees === 1 ? this.copy.holdsOne : this.copy.holds, values);
  });
  protected readonly progress = computed(() => {
    const { state } = this.cloud.status();
    return state.type === 'catchingUp' && state.progress ? state.progress : this.cutAt();
  });
  protected readonly going = computed(() => !this.done() && this.cutWords() === null);
  protected readonly offersGoOn = computed(() => this.cutWords() !== null || this.refusalWords() !== null);
  protected readonly stoppable = computed(() => this.going() && this.refusalWords() === null);
  /** Which ask for the space is the one being waited for. */
  private run = 0;
  protected readonly counted = computed(() => {
    const at = this.progress();
    return at && at.total > 0 ? fill(this.copy.files, { done: String(at.done), total: String(at.total) }) : '';
  });
  protected readonly cutWords = computed(() => {
    const at = this.cutAt();
    return at ? fill(this.copy.cutWhy, { done: String(at.done), total: String(at.total) }) : null;
  });
  /** Its own files are there: the library can open while the rest arrives. */
  protected readonly canEnter = computed(() => this.step() === 'bringing' && (this.done() || this.entered() === this.folder()));
  /** The folder of the space that opened while it was coming. */
  private readonly entered = signal<string | null>(null);

  constructor() {
    inject(DestroyRef).onDestroy(() => this.letGo());
    effect(() => { this.cloud.bringing = this.step() === 'bringing'; });
    const kept = read();
    if (kept) {
      this.address.set(kept.address);
      this.user.set(kept.user);
      this.folder.set(kept.folder);
      this.elsewhere.set(!kept.github);
      this.step.set('bringing');
      void this.bring();
    } else {
      void this.engine.defaultAuthorFolder().then((path) => {
        if (path && !this.folder()) this.folder.set(`${path}/Vivarium`);
      }).catch(() => undefined);
    }
    void listenTo(inject(DestroyRef), this.engine.onSpaceChanged, () => this.entered.set(this.folder()));
  }

  private async request(): Promise<Parameters<Engine['findCloudCopy']>[0]> {
    return {
      address: this.address().trim(), user: this.user().trim() || null, key: this.key() || null, github: this.atGithub(),
      device: await this.engine.cloudDeviceName(), join: false, folder: this.folder() || null,
    };
  }

  protected async look(): Promise<void> {
    if (this.busy() || !this.address().trim()) return;
    await this.ask(async () => {
      const outcome = await this.cloud.findCopy(await this.request());
      if (outcome.type === 'found') {
        this.found.set(outcome.found);
        this.step.set('found');
      } else if (outcome.type === 'refused') this.refusal.set(outcome.why.type);
    });
  }

  protected async change(): Promise<void> {
    const picked = await this.space.pickFolder().catch(() => null);
    if (picked) this.folder.set(picked);
  }

  protected async bring(): Promise<void> {
    if (this.busy() || !this.folder()) return;
    this.stopAgain();
    this.step.set('bringing');
    this.cutAt.set(null);
    localStorage.setItem(KEPT, JSON.stringify({ address: this.address().trim(), user: this.user().trim(), folder: this.folder(), github: this.atGithub() } satisfies Kept));
    const run = ++this.run;
    await this.ask(async () => {
      const outcome = await this.cloud.bring(await this.request());
      if (run === this.run) this.came(outcome);
    });
  }

  /** «Parar»: what is here stays, and «Traer mi espacio» goes on from it. */
  protected stop(): void {
    this.run += 1;
    this.stopAgain();
    localStorage.removeItem(KEPT);
    void this.cloud.stopBringing();
    this.busy.set(false);
    this.cutAt.set(null);
    this.step.set(this.found() ? 'found' : 'choose');
  }

  private came(outcome: CloudOutcome): void {
    if (outcome.type === 'done') {
      localStorage.removeItem(KEPT);
      this.done.set(true);
      return;
    }
    if (outcome.type !== 'refused') return;
    const { why } = outcome;
    this.refusal.set(why.type);
    if (why.type === 'cut') {
      this.cutAt.set(why.progress);
      this.again = setTimeout(() => void this.bring(), AGAIN_MS);
    } else if (why.type !== 'offline') {
      localStorage.removeItem(KEPT);
      this.step.set('choose');
    }
  }

  private async ask(what: () => Promise<void>): Promise<void> {
    this.busy.set(true);
    this.refusal.set(null);
    try {
      await what();
    } catch {
      this.refusal.set('failed');
    } finally {
      this.busy.set(false);
    }
  }

  private stopAgain(): void {
    if (this.again) clearTimeout(this.again);
    this.again = null;
  }

  /** She left the column: once she is in, the space itself goes on with what is still to come. */
  private letGo(): void {
    this.run += 1;
    this.stopAgain();
    this.cloud.bringing = false;
  }

  /** «Empezar en una carpeta nueva»: back to the Welcome's own space. */
  protected startNew(): void {
    this.leave();
    this.back.emit();
  }

  protected leave(): void {
    this.stopAgain();
    localStorage.removeItem(KEPT);
    void this.github.cancel();
    if (this.step() === 'choose') this.back.emit();
    else this.step.set('choose');
  }

  /** The copies at GitHub: the first is chosen, and she can choose another. */
  protected listed(copies: readonly GithubCopy[]): void {
    const [first] = copies;
    if (!first) return;
    this.copies.set(copies);
    this.choose(first);
    this.step.set('found');
  }

  protected choose(copy: GithubCopy): void {
    this.address.set(copy.address);
    this.found.set(copy.found);
  }

  protected useAddress(): void {
    void this.github.cancel();
    this.elsewhere.set(true);
    this.address.set('');
    this.refusal.set(null);
  }

  protected otherAccount(): void {
    this.step.set('choose');
    void this.github.start(true);
  }

  protected async enter(): Promise<void> {
    await this.space.load();
    if (this.space.status()?.kind === 'space') localStorage.removeItem(KEPT);
  }
}
