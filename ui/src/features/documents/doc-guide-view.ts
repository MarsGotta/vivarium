import { ChangeDetectionStrategy, Component, ViewEncapsulation, computed, inject, input, signal, viewChild } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { GuideItemView, GuideView, SpaceDocument } from '../../engine/bindings';
import { PracticeStore } from '../../state/practice.store';
import { SpaceStore } from '../../state/space.store';
import { DocNotes } from './doc-notes';
import { GuideChecklist, GuideFocus, GuideHistory, GuideQuote, GuideSecond } from './guide-parts';

/**
 * The practice guide's Vista, as DocGuia draws it: what the author practises now with how it is not done and how it is, in
 * how many of the last parts the log says it was worked on and «Dar por asentado»; what else is practised; a reader's words;
 * «Antes de publicar, mírate esto», the list that also shows in Revisar; and «Lo que ya tienes». Every part is the author's own
 * paragraph: a double click edits it in place. Its inputs are the API the practice screen calls it with.
 */
@Component({
  selector: 'vv-doc-guide-view',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [KiIcon, DocNotes, GuideChecklist, GuideFocus, GuideHistory, GuideQuote, GuideSecond],
  template: `
    <p class="vv-meta bar">
      <ki-icon class="bar-icon" name="target" aria-hidden="true" />{{ spaceLine() }}<span class="reminder">{{ copy.reminder }}</span>
    </p>
    <h1 class="dg-title">{{ copy.title }}</h1>
    <div class="dg-now">
      <vv-guide-focus [item]="view().now[0] ?? null" [busy]="busy()" (settle)="settle($event)" />
      <div class="dg-side">
        @for (item of others(); track item.blockId) {
          <vv-guide-second [item]="item" />
        }
        <vv-guide-quote [guide]="view()" />
      </div>
    </div>
    @if (failed()) {
      <p class="vv-meta failed" role="status">{{ copy.failed }}</p>
    }
    <div class="dg-cols">
      <section class="dg-box" [attr.aria-label]="copy.beforeLabel">
        <h2 class="vv-doc-h2">{{ copy.before }} <span class="vv-meta">{{ copy.beforeHint }}</span></h2>
        @if (view().checklist; as list) {
          <vv-guide-checklist [list]="list" [revision]="revision()" />
        }
      </section>
      <section class="dg-box" [attr.aria-label]="copy.haveLabel">
        <h2 class="vv-doc-h2">{{ copy.have }} <span class="vv-meta">{{ copy.haveHint }}</span></h2>
        <vv-guide-history [guide]="view()" />
      </section>
    </div>
    <vv-doc-notes [notes]="view().notes" />
  `,
  styleUrl: './doc-guide-view.css',
})
export class DocGuideView {
  /** The document of the author space it shows: the practice guide. */
  readonly document = input<SpaceDocument>('practiceGuide');
  /** What the engine read in the guide for its view. */
  readonly view = input.required<GuideView>();
  /** When the guide's last saved version was made, in seconds since 1970. */
  readonly updatedAt = input(0);
  /** The guide's bytes the view was read from, which its changes are written over. */
  readonly revision = input('');
  protected readonly copy = es.guideView;
  private readonly practice = inject(PracticeStore);
  private readonly space = inject(SpaceStore);
  private readonly focus = viewChild(GuideFocus);
  protected readonly busy = signal(false);
  protected readonly failed = signal(false);
  protected readonly others = computed(() => this.view().now.slice(1));
  protected readonly spaceLine = computed(() => {
    const status = this.space.status();
    return fill(this.copy.space, { space: status?.kind === 'space' ? status.folder : '' });
  });

  /** «Dar por asentado», once the author confirmed it: one write of the guide, read again after. */
  protected async settle(item: GuideItemView): Promise<void> {
    if (this.busy()) return;
    this.busy.set(true);
    const done = await this.practice.guideAction(this.revision(), { kind: 'settle', blockId: item.blockId });
    this.failed.set(!done);
    this.focus()?.asking.set(false);
    this.busy.set(false);
  }
}
