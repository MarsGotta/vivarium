import { ChangeDetectionStrategy, Component, Injectable, computed, inject, input, signal } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { es } from '../copy/es';
import { Engine } from '../engine/engine.service';

/** One thing to do in a view: what to do, in bold, and what for. */
export interface Hint {
  readonly act: string;
  readonly rest: string;
}

/**
 * Which views already explained themselves to the author (ComoSeUsa): kept in the space's settings by the engine, one name
 * per view. While it has not been read nothing is shown, so the line never flashes for someone who dismissed it.
 */
@Injectable({ providedIn: 'root' })
export class HowTo {
  private readonly engine = inject(Engine);
  private readonly views = signal<readonly string[] | null>(null);
  private asked = false;

  unseen(view: string): boolean {
    if (!this.asked) {
      this.asked = true;
      void this.keep(this.engine.howTos());
    }
    return this.views()?.includes(view) === false;
  }

  seen(view: string): void {
    void this.keep(this.engine.howTos(view));
  }

  again(view: string): void {
    void this.keep(this.engine.howTos(null, view));
  }

  private async keep(answer: Promise<readonly string[]>): Promise<void> {
    const views = await answer.catch(() => null);
    if (views) this.views.set(views);
  }
}

/** The line that explains a view the first time, with «Entendido». */
@Component({
  selector: 'vv-how-to',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  template: `
    @if (shown()) {
      <div class="help" role="note">
        @for (hint of hints(); track hint.act) {
          <span><b>{{ hint.act }}</b> {{ hint.rest }}</span>
        }
        <ki-button class="got" variant="quaternary" size="xs" (click)="howTo.seen(view())">{{ copy.understood }}</ki-button>
      </div>
    }
  `,
  styles: `
    :host { display: contents; }
    .help { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 20px; margin-top: 14px; padding: 8px 8px 8px 16px; border-radius: 10px; background: var(--vv-moss-wash); font-size: 13px; line-height: 20px; color: var(--vv-ink-2); }
    .help b { font-weight: 600; color: var(--vv-ink); }
    .got { margin-left: auto; }
  `,
})
export class HowToLine {
  /** The view's name, as the settings keep it. */
  readonly view = input.required<string>();
  readonly hints = input.required<readonly Hint[]>();
  protected readonly copy = es.views;
  protected readonly howTo = inject(HowTo);
  protected readonly shown = computed(() => this.howTo.unseen(this.view()));
}

/** The «?» that brings the explanation back. */
@Component({
  selector: 'vv-how-to-button',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiIconButton],
  template: `<ki-icon-button variant="quaternary" size="sm" [label]="label()" (click)="howTo.again(view())"><ki-icon name="circle-help" /></ki-icon-button>`,
  styles: ':host { display: contents; }',
})
export class HowToButton {
  readonly view = input.required<string>();
  /** «Cómo se usa la Escaleta». */
  readonly label = input.required<string>();
  protected readonly howTo = inject(HowTo);
}
