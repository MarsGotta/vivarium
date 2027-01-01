import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { Reading } from '../../../state/writing/editor-session.store';
import { VersionProse } from './version-prose';
import { Waits } from '../../../shared/waits';

/** A version of the branch read in place of the editor, as Versiones draws it: a bar with what it is, and its prose below. */
@Component({
  selector: 'vv-version-reader',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, VersionProse, Waits],
  template: `
    <div class="version-bar" role="status">
      <ki-icon class="version-icon" name="history" aria-hidden="true" />
      <span class="version-text"><strong>{{ version().name }}</strong>{{ ' ' }}<span class="version-dim">· {{ copy.readOnly }}</span></span>
      <div class="grow"></div>
      <ki-button variant="quaternary" size="sm" [waits]="busy()" (click)="back.emit()">{{ copy.back }}</ki-button>
      <ki-button variant="primary" size="sm" [disabled]="version().issue === 'unreadable'" [waits]="busy()" (click)="restore.emit()">{{ copy.restore }}</ki-button>
    </div>
    <div class="version-body">
      <div class="version-column">
        <h1>{{ label() }}</h1>
        @if (version().blocks; as blocks) {
          <vv-version-prose [blocks]="blocks" />
        }
        <p class="vv-meta version-note">{{ note() }}</p>
      </div>
    </div>
  `,
  styles: `
.version-bar {
  flex: none;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 12px;
  padding: 12px 20px 12px 32px;
  background: var(--vv-sunk);
  border-bottom: 1px solid var(--vv-line);
}

.version-icon {
  width: 16px;
  height: 16px;
  color: var(--vv-ink-2);
}

.version-text {
  font-size: 13px;
}

.version-dim {
  color: var(--vv-ink-2);
}

.grow {
  flex: 1 1 auto;
}

.version-body {
  flex: 1 1 auto;
  min-height: 0;
  overflow-y: auto;
  scrollbar-width: none;
  padding: 40px 32px 0;
}

.version-body::-webkit-scrollbar {
  display: none;
}

.version-column {
  max-width: var(--vv-text-measure, 640px);
  margin: 0 auto;
  padding-bottom: 96px;
}

.version-column h1 {
  margin: 0 0 28px;
  color: var(--vv-ink-2);
}

.version-note {
  margin: 16px 0 0;
}


h1 {
  margin: 0;
  font-family: var(--vv-font-prose);
  font-size: calc(32px * var(--vv-text-scale, 1));
  line-height: calc(40px * var(--vv-text-scale, 1));
  font-weight: 500;
  letter-spacing: -0.01em;
}

:host {
  display: contents;
}
  `,
})
export class VersionReader {
  readonly version = input.required<Reading>();
  readonly label = input('');
  readonly note = input('');
  readonly busy = input(false);
  readonly back = output();
  readonly restore = output();
  protected readonly copy = es.versions;
}
