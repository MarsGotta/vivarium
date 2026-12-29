import { ChangeDetectionStrategy, Component, computed, inject, input, signal } from '@angular/core';
import { KiButton, KiSpinner } from '@kimen/angular';
import { es } from '../../copy/es';
import { CloudGithubStore } from '../../state/cloud-github.store';

/** «Entra en GitHub»: the code she types in the browser, how the wait goes and what to do when it ends badly. */
@Component({
  selector: 'vv-cloud-sign-in',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiSpinner],
  templateUrl: './cloud-sign-in.html',
  styleUrl: './cloud-sign-in.css',
})
export class CloudSignIn {
  /** To bring a space she enters with the account the copy is in. */
  readonly bringing = input(false);
  protected readonly github = inject(CloudGithubStore);
  protected readonly copy = es.cloud.github;
  protected readonly copied = signal(false);
  protected readonly waiting = computed(() => {
    const state = this.github.signIn();
    return state.type === 'waiting' ? state : null;
  });
  protected readonly lines = computed(() => this.bringing()
    ? [this.copy.accountBring, this.copy.typeCode, this.copy.allowBring]
    : [this.copy.account, this.copy.typeCode, this.copy.allow]);
  /** How it ended, when it did not let her in. */
  protected readonly ended = computed(() => {
    const words = this.copy;
    switch (this.github.signIn().type) {
      case 'codeExpired': return { title: words.expired, why: words.expiredWhy, action: words.another };
      case 'noPermission': return { title: words.refused, why: words.refusedWhy, action: words.again };
      case 'offline': return { title: words.refused, why: es.cloud.refusal.offline, action: words.again };
      case 'failed': return { title: words.refused, why: '', action: words.again };
      default: return null;
    }
  });

  protected async copyCode(code: string): Promise<void> {
    await navigator.clipboard?.writeText(code).then(() => this.copied.set(true)).catch(reportError);
  }

  protected again(): void {
    this.copied.set(false);
    void this.github.start(true);
  }
}
