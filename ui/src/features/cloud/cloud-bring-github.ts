import { ChangeDetectionStrategy, Component, effect, inject, output, signal, untracked } from '@angular/core';
import { KiButton, KiSpinner } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { CloudRefusal, GithubCopy } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { CloudGithubStore } from '../../state/cloud/cloud-github.store';
import { CloudSignIn } from './cloud-sign-in';

/** «Entra en GitHub» to bring a space: once she is in, it asks which copies there are. */
@Component({
  selector: 'vv-cloud-bring-github',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [CloudSignIn, KiButton, KiSpinner],
  template: `
    @if (github.signIn().type === 'signedIn') {
      @if (none(); as login) {
        <b>{{ copy.none }}</b>
        <p>{{ why(login) }}</p>
        <div class="acts">
          <ki-button variant="secondary" size="sm" (click)="otherAccount()">{{ account }}</ki-button>
          <ki-button variant="quaternary" size="sm" (click)="startNew.emit()">{{ copy.startNew }}</ki-button>
        </div>
      } @else if (failed(); as words) {
        <p role="alert">{{ words }}</p>
      } @else {
        <ki-spinner size="sm" [label]="waiting" />
      }
    } @else {
      <vv-cloud-sign-in [bringing]="true" />
    }
  `,
  styles: `
    :host { display: block; font-size: 13px; line-height: 20px; }
    b { font-size: 15px; font-weight: 600; }
    p { margin: 4px 0 12px; color: var(--vv-ink-2); }
    .acts { display: flex; flex-wrap: wrap; gap: 6px; }
  `,
})
export class CloudBringGithub {
  readonly found = output<readonly GithubCopy[]>();
  /** «Empezar en una carpeta nueva». */
  readonly startNew = output();
  protected readonly copy = es.cloud.bring;
  protected readonly account = es.cloud.github.otherAccount;
  /** The account she is signed in as, when it holds no copy. */
  protected readonly none = signal<string | null>(null);
  protected readonly github = inject(CloudGithubStore);
  private readonly engine = inject(Engine);
  protected readonly waiting = es.cloud.github.waiting;
  protected readonly failed = signal<string | null>(null);

  constructor() {
    void this.github.start();
    effect(() => {
      const state = this.github.signIn().type;
      untracked(() => {
        if (state === 'signedIn') void this.look();
      });
    });
  }

  protected why(login: string): string {
    return fill(this.copy.noneWhy, { login });
  }

  protected otherAccount(): void {
    this.none.set(null);
    void this.github.start(true);
  }

  private login(): string {
    const state = this.github.signIn();
    return state.type === 'signedIn' ? state.login : '';
  }

  private async look(): Promise<void> {
    this.failed.set(null);
    this.none.set(null);
    try {
      const listed = await this.engine.githubCopies();
      if (listed.type === 'refused') this.failed.set(words(listed.why.type));
      else if (listed.copies.length === 0) this.none.set(this.login());
      else this.found.emit(listed.copies);
    } catch {
      this.failed.set(es.cloud.github.refused);
    }
  }
}

function words(why: CloudRefusal['type']): string {
  return why === 'offline' ? es.cloud.refusal.offline : es.cloud.github.refused;
}
