import { DestroyRef, Injectable, inject, resource, signal } from '@angular/core';
import type { ArchivedReceipt, ClaudeStatus, CodexStatus, HealthFinding } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { DictationStore } from '../language/dictation.store';

/** How often the connections are looked at again, and the least that may pass between two looks. */
const EVERY = 5 * 60_000;
const LEAST = 60_000;

/**
 * What the project health knows that is not in the work's files: the state of the connections and of the
 * dictation model. The cards already tell it when the author is on them; this keeps looking quietly, so a
 * connection that stopped answering shows up in the health without anyone opening Connections.
 */
@Injectable({ providedIn: 'root' })
export class HealthStore {
  private readonly engine = inject(Engine);
  private readonly dictation = inject(DictationStore);
  private lastLook = 0;
  /** What the CLIs answered the last time, or null before the first answer. */
  readonly services = signal<{ claude: ClaudeStatus; codex: CodexStatus } | null>(null);
  /** The findings of those states, computed by the engine. */
  readonly live = resource({
    params: () => {
      const services = this.services();
      const model = this.dictation.model();
      return services && model ? { services, model } : undefined;
    },
    loader: ({ params }): Promise<HealthFinding[]> => this.engine.liveHealth(params.services.claude, params.services.codex, params.model),
  });

  constructor() {
    void this.look();
    const timer = window.setInterval(() => void this.look(), EVERY);
    const onFocus = (): void => void this.look();
    window.addEventListener('focus', onFocus);
    inject(DestroyRef).onDestroy(() => {
      window.clearInterval(timer);
      window.removeEventListener('focus', onFocus);
    });
  }

  /** Looks at both CLIs, unless that was done a minute ago. A CLI that does not answer counts as failing. */
  async look(force = false): Promise<void> {
    if (!force && Date.now() - this.lastLook < LEAST) return;
    this.lastLook = Date.now();
    const [claude, codex] = await Promise.all([
      this.engine.claudeStatus().catch((): ClaudeStatus => ({ kind: 'error' })),
      this.engine.codexConnection(false).catch((): CodexStatus => ({ kind: 'error' })),
    ]);
    this.services.set({ claude, codex });
  }

  /** Which root keeps an alias several of them have; the others let it go. */
  resolveAlias(workId: string, alias: string, rootId: string): Promise<void> {
    return this.engine.resolveAlias(workId, alias, rootId);
  }

  /** An alias that is part of other names stays on its root. */
  keepAlias(workId: string, alias: string): Promise<void> {
    return this.engine.keepAlias(workId, alias);
  }

  dropAlias(workId: string, alias: string): Promise<void> {
    return this.engine.dropAlias(workId, alias);
  }

  rebuildIndex(workId: string): Promise<void> {
    return this.engine.rebuildIndex(workId);
  }

  /** A document the tree misses comes back from the versions. */
  recoverFile(workId: string, path: string): Promise<void> {
    return this.engine.recoverFile(workId, path);
  }

  /** «Traer a Raíces»: the notes kept in the archive become roots. */
  bringArchived(workId: string, fingerprint: string): Promise<ArchivedReceipt> {
    return this.engine.bringArchivedRoots(workId, fingerprint);
  }

  /** «Ahora no»: they are not offered again until the archive changes. */
  declineArchived(workId: string, fingerprint: string): Promise<void> {
    return this.engine.declineArchivedRoots(workId, fingerprint);
  }
}
