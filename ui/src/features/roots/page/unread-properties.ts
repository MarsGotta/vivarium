import { ChangeDetectionStrategy, Component, computed, inject, linkedSignal, signal } from '@angular/core';
import { KiAlert, KiButton } from '@kimen/angular';
import { es } from '../../../copy/es';
import { Engine } from '../../../engine/engine.service';
import { unreadHeading } from '../../../rules/roots/root-page';
import { RootPageStore } from '../../../state/roots/root-page.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';

/** Entries of the header that do not read as properties: how many, and their text as it stands, only to read (EstadosRaiz). */
@Component({
  selector: 'vv-unread-properties',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiAlert, KiButton],
  template: `
    @if (unread().length) {
      <ki-alert tone="warning" [heading]="heading()">{{ copy.detail }}
        <ki-button slot="actions" variant="secondary" size="sm" (click)="shown.set(!shown())">{{ unread().length === 1 ? copy.showOne : copy.show }}</ki-button>
        <ki-button slot="actions" variant="quaternary" size="sm" (click)="openFile()">{{ openWords }}</ki-button>
      </ki-alert>
      @if (shown()) {
        @for (entry of unread(); track $index) {
          <pre tabindex="0">{{ entry }}</pre>
        }
      }
      @if (failed()) {
        <p class="vv-meta" role="status">{{ failedWords }}</p>
      }
    }
  `,
  styles: `
    :host { display: contents; }
    pre { margin: 8px 0 0; padding: 10px 12px; border-radius: 8px; background: var(--vv-sunk); font-size: calc(12px * var(--vv-text-scale, 1)); white-space: pre-wrap; overflow-wrap: anywhere; user-select: text; }
  `,
})
export class UnreadProperties {
  private readonly page = inject(RootPageStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly engine = inject(Engine);
  protected readonly copy = es.roots.unread;
  protected readonly openWords = es.roots.openFile;
  protected readonly failedWords = es.roots.openFileFailed;
  protected readonly unread = computed(() => this.page.data()?.unread ?? []);
  /** Closed again on every other root. */
  protected readonly shown = linkedSignal({ source: () => this.page.rootId(), computation: () => false });
  protected readonly failed = signal(false);
  protected readonly heading = computed(() => unreadHeading(this.unread().length));

  /** The author's own editor opens the file, as for a header that cannot be read at all. */
  protected async openFile(): Promise<void> {
    const workId = this.openWork.id();
    const rootId = this.page.rootId();
    if (!workId || !rootId) return;
    this.failed.set(false);
    try {
      await this.engine.openInDefaultApp({ kind: 'root', workId, rootId });
    } catch {
      this.failed.set(true);
    }
  }
}
