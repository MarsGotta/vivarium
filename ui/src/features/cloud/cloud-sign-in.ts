import { ChangeDetectionStrategy, Component, computed, inject, input, signal } from '@angular/core';
import { KiButton, KiIcon, KiSpinner } from '@kimen/angular';
import { es } from '../../copy/es';
import { CloudGithubStore } from '../../state/cloud/cloud-github.store';

/** «Entra en GitHub»: the code she types in the browser, how the wait goes and what to do when it ends badly. */
@Component({
  selector: 'vv-cloud-sign-in',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiSpinner],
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
  /** How it ended, when it did not let her in: a code that no longer works is told by the code itself. */
  protected readonly ended = computed(() => {
    const words = this.copy;
    const refused = (why: string) => ({ code: '', title: words.refused, why, action: words.again });
    switch (this.github.signIn().type) {
      case 'codeExpired': return { code: this.github.lastCode(), title: '', why: words.expiredWhy, action: words.another };
      case 'noPermission': return refused(words.refusedWhy);
      case 'offline': return refused(es.cloud.refusal.offline);
      case 'failed': return refused('');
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
