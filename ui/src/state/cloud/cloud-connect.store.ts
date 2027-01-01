import { Injectable, computed, effect, inject, signal, untracked } from '@angular/core';
import { es, fill } from '../../copy/es';
import type { CloudFound, CloudOutcome, CloudRefusal } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { CloudGithubStore } from './cloud-github.store';
import { CloudStore } from './cloud.store';

export type ConnectStep = 'where' | 'github' | 'address' | 'uploading' | 'exists' | 'notEmpty' | 'noAccess';

export type ConnectPlace = 'github' | 'other';

/** Connecting a space to its copy, in the steps of Copia.dc.html. What she typed stays while the dialog is open. */
@Injectable({ providedIn: 'root' })
export class CloudConnectStore {
  private readonly engine = inject(Engine);
  private readonly cloud = inject(CloudStore);
  private readonly github = inject(CloudGithubStore);
  private readonly copy = es.cloud;
  readonly step = signal<ConnectStep | null>(null);
  /** Where the copy goes. GitHub comes first whenever it can be used. */
  readonly place = signal<ConnectPlace>('github');
  readonly address = signal('');
  readonly user = signal('');
  readonly key = signal('');
  readonly busy = signal(false);
  readonly refusal = signal<CloudRefusal['type'] | null>(null);
  readonly found = signal<CloudFound | null>(null);
  /** The repository of hers that has the copy's name and Vivarium cannot see. */
  private readonly taken = signal<string | null>(null);
  /** «Qué se sube» and «¿Desconectar la copia?», which the page draws over itself. */
  readonly sends = signal(false);
  readonly disconnecting = signal(false);

  readonly refusalWords = computed(() => {
    const words = this.copy.refusal;
    switch (this.refusal()) {
      case null: return null;
      case 'badAddress': return words.badAddress;
      case 'offline': return words.offline;
      case 'noRoom': return words.noRoom;
      case 'noVersions': return words.noVersions;
      case 'tooDeep': return words.tooDeepSpace;
      case 'folderTaken': return words.folderTaken;
      // At GitHub there is no address, user nor key to look over.
      default: return this.place() === 'github' ? this.copy.github.refused : words.noEntry;
    }
  });

  /** What is missing at GitHub once she is in. */
  readonly accessWords = computed(() => {
    const name = this.taken();
    return name ? fill(this.copy.github.takenWhy, { name }) : this.copy.github.installWhy;
  });

  constructor() {
    // Back from the page where Vivarium is given its access: it goes on by itself.
    window.addEventListener('focus', () => {
      if (this.step() === 'noAccess') void this.create();
    });
    // The first upload ends by itself: the dialog that was waiting for it closes and says so.
    effect(() => {
      const state = this.cloud.status().state.type;
      untracked(() => {
        if (this.step() !== 'uploading' || state === 'catchingUp' || state === 'notConnected') return;
        this.close();
        if (state === 'upToDate') this.cloud.say(this.copy.connectFlow.done);
      });
    });
    // Once she is in at GitHub, the copy is made with nothing more to press.
    effect(() => {
      const state = this.github.signIn().type;
      untracked(() => {
        if (this.step() === 'github' && state === 'signedIn') void this.create();
      });
    });
  }

  /** From the first step. */
  start(): void {
    this.clear('', '');
    this.step.set('where');
  }

  /** Straight to the way into the copy she had, to get in again. */
  enterAgain(): void {
    const { address, user, github } = this.cloud.status();
    if (github && this.github.available()) {
      this.clear('', '');
      this.step.set('github');
      void this.github.start(true);
    } else {
      this.clear(address ?? '', user ?? '');
      this.place.set('other');
      this.step.set('address');
    }
  }

  private clear(address: string, user: string): void {
    this.address.set(address);
    this.user.set(user);
    this.key.set('');
    this.refusal.set(null);
    this.place.set(this.github.available() ? 'github' : 'other');
  }

  /** «Seguir», from the first step. */
  next(): void {
    if (this.place() === 'other' || !this.github.available()) return this.go('address');
    this.go('github');
    if (this.github.signIn().type === 'signedIn') void this.create();
    else void this.github.start(true);
  }

  close(): void {
    void this.github.cancel();
    this.step.set(null);
    this.key.set('');
  }

  go(step: ConnectStep): void {
    if (this.step() === 'github' && step !== 'github') void this.github.cancel();
    this.refusal.set(null);
    this.step.set(step);
  }

  /** The private repository at GitHub. `join` puts together what is there; `another` asks for one with another name. */
  async create(join = false, another = false): Promise<void> {
    await this.ask(async (device) => this.engine.createGithubCopy({ device, join, another }));
  }

  /** «Sí, juntarlas», at whichever of the two places she chose. */
  async join(): Promise<void> {
    await (this.place() === 'github' ? this.create(true) : this.connect(true));
  }

  async connect(join = false): Promise<void> {
    if (!this.address().trim()) return;
    await this.ask(async (device) => this.engine.connectCloud({
      address: this.address().trim(), user: this.user().trim() || null, key: this.key() || null, device, join, folder: null,
    }));
  }

  private async ask(what: (device: string) => Promise<CloudOutcome>): Promise<void> {
    if (this.busy()) return;
    this.busy.set(true);
    this.refusal.set(null);
    // Getting in again during a download answers when it ends: the page behind shows how far it is meanwhile.
    if (this.cloud.status().cut) this.step.set(null);
    try {
      this.came(await what(await this.engine.cloudDeviceName()));
    } catch {
      this.refusal.set('failed');
    } finally {
      this.busy.set(false);
    }
    await this.cloud.refresh();
  }

  private came(outcome: CloudOutcome): void {
    if (outcome.type === 'done') {
      this.cloud.status.set(outcome.status);
      this.step.set('uploading');
    } else if (outcome.type === 'refused') this.refused(outcome.why);
  }

  private refused(why: CloudRefusal): void {
    switch (why.type) {
      case 'alreadyACopy':
        this.found.set(why.found);
        return this.step.set('exists');
      case 'notEmpty': return this.step.set('notEmpty');
      case 'noAccess':
        this.taken.set(why.taken);
        return this.step.set('noAccess');
      case 'inICloud':
        this.close();
        return this.cloud.inICloud.set(true);
      default:
        this.refusal.set(why.type);
        this.step.set(this.place() === 'github' ? 'github' : 'address');
    }
  }
}
