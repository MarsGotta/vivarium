import { ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { KiButton, KiIcon, KiProgress } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { DraftStore } from '../../state/draft.store';
import { DictateButton } from '../dictation';

/** A work with no branch: EstadosEditor's «Árbol vacío», centred in the editor. */
@Component({
  selector: 'vv-empty-tree',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon],
  template: `
    <section class="empty-tree" [attr.aria-label]="copy.emptyTree">
      <span class="title">{{ copy.emptyTree }}</span>
      <span class="body">{{ body() }}</span>
      <div class="actions">
        <ki-button variant="primary" size="sm" [disabled]="busy()" (click)="create.emit()">
          <ki-icon slot="start" name="plus" />{{ copy.firstBranch }}
        </ki-button>
        @if (plans()) {
          <ki-button variant="quaternary" size="sm" [disabled]="!canAsk()" (click)="outline.emit()">{{ copy.askOutline }}</ki-button>
        }
      </div>
    </section>
  `,
  styles: `
    .empty-tree {
      position: absolute;
      inset: 0;
      display: flex;
      flex-direction: column;
      align-items: center;
      justify-content: center;
      gap: 10px;
      text-align: center;
    }

    .title {
      font-family: var(--vv-font-prose);
      font-size: 22px;
      line-height: 30px;
      font-weight: 500;
    }

    .body {
      max-width: 360px;
      font-size: 13px;
      line-height: 20px;
      color: var(--vv-ink-2);
    }

    .actions {
      display: flex;
      gap: 6px;
      padding-top: 6px;
    }
  `,
})
export class EmptyTree {
  readonly busy = input(false);
  readonly canAsk = input(false);
  /** What a branch of this work can be, in the words of its kit. */
  readonly body = input('');
  /** Whether the work's kit plans what is to come, and so has an outline to ask for. */
  readonly plans = input(true);
  readonly create = output();
  readonly outline = output();
  protected readonly copy = es.editor;
}

/** An empty branch offers a draft under the place to write: EstadosEditor's «Rama vacía». */
@Component({
  selector: 'vv-empty-branch',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [DictateButton, KiButton],
  template: `
    <section class="card" [attr.aria-label]="copy.askDraft">
      <span class="title">{{ copy.askDraft }}</span>
      @if (direction()) {
        <span class="line">{{ copy.toMove }} <span class="direction">{{ direction() }}</span> <span class="vv-meta">{{ copy.fromOutline }}</span></span>
      }
      <div class="actions">
        <ki-button variant="secondary" size="sm" (click)="requested.emit()">{{ drafts.request }}</ki-button>
        <vv-dictate-button />
      </div>
    </section>
  `,
  styles: `
    .card {
      display: flex;
      flex-direction: column;
      gap: 8px;
      margin-top: 16px;
      padding: 12px;
      border: 1px solid var(--vv-line);
      border-radius: 12px;
      background: var(--vv-raised);
    }

    .title {
      font-size: 13px;
      font-weight: 600;
    }

    .line {
      font-size: 13px;
      line-height: 20px;
      color: var(--vv-ink-2);
    }

    .direction {
      color: var(--vv-ink);
    }

    .actions {
      display: flex;
      gap: 6px;
    }
  `,
})
export class EmptyBranch {
  readonly direction = input('');
  readonly requested = output();
  protected readonly copy = es.editor;
  protected readonly drafts = es.drafts;
}

/** A draft being written: «Borrador generándose» draws a dashed block under the prose. */
@Component({
  selector: 'vv-drafting',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiProgress],
  template: `
    <section class="block" [attr.aria-label]="running()">
      <div class="head">
        <ki-progress shape="circular" indeterminate [label]="copy.generating" />
        <span class="title">{{ running() }}</span>
        <ki-button class="stop" variant="quaternary" size="xs" (click)="stopped.emit()">{{ copy.stop }}</ki-button>
      </div>
    </section>
    <span class="vv-meta note">{{ copy.keepWriting }}</span>
  `,
  styles: `
    .block {
      margin-top: 16px;
      border: 1px dashed var(--vv-line-2);
      border-radius: 12px;
      background: var(--vv-draft);
      overflow: hidden;
    }

    .head {
      display: flex;
      align-items: center;
      gap: 8px;
      padding: 10px 14px;
    }

    ki-progress {
      --ki-progress-circular-size: 16px;
      --ki-progress-circular-track-width: 2px;
      flex: none;
    }

    .title {
      font-size: 13px;
      font-weight: 600;
    }

    .stop {
      margin-inline-start: auto;
    }

    .note {
      display: block;
      margin-top: 8px;
    }
  `,
})
export class Drafting {
  readonly stopped = output();
  private readonly drafts = inject(DraftStore);
  protected readonly copy = es.drafts;
  protected readonly running = computed(() => fill(this.copy.running, { model: es.settings.modelNames[this.drafts.model()] }));
}
