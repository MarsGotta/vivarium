import { ChangeDetectionStrategy, Component, ViewEncapsulation, computed, inject, input } from '@angular/core';
import { KiIcon, KiIconButton, KiTooltip } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { ToneView } from '../../engine/bindings';
import { savedDay } from '../../rules/documents/document-views';
import { firstName } from '../../rules/documents/tone-guide';
import { AuthorPages } from '../../state/shell/author-pages';
import { SpaceStore } from '../../state/library/space.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';
import { DocNotes } from './doc-notes';
import { ToneHeads } from './tone-heads';
import { ToneDial, ToneLists } from './tone-parts';
import { ToneQuotes } from './tone-quotes';

/**
 * The Tono's Vista, as DocTono draws it: how the work sounds, its three layers (this work, the author's voice and the craft;
 * the one above wins), its four dials with the author's sentence under each, a card per head that tells the work with its
 * example, and the lists of what it does and never does, with what Revisar finds of each «nunca» rule that names one of its
 * checks. Every part is the author's own paragraph: a press writes in it where it is, and what the text does not say shows
 * empty with «Añadir». Its inputs are the API the frame calls it with: the work, the document and the view's data.
 */
@Component({
  selector: 'vv-doc-tone-view',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [KiIcon, KiIconButton, KiTooltip, DocNotes, ToneDial, ToneHeads, ToneLists, ToneQuotes],
  template: `
    <p class="vv-meta bar">
      <ki-icon class="bar-icon" name="audio-lines" aria-hidden="true" />{{ copy.eyebrow }}
      <ki-tooltip [label]="copy.help" placement="bottom">
        <ki-icon-button variant="quaternary" size="xs" [label]="copy.helpLabel"><ki-icon name="circle-help" /></ki-icon-button>
      </ki-tooltip>
      <span class="updated">{{ updated() }}</span>
    </p>
    <h1 class="dn-title">{{ copy.title }} <i>{{ title() }}</i></h1>
    <div class="dn-top">
      <section class="dn-box" [attr.aria-label]="copy.layersLabel">
        <h2 class="vv-doc-h2">{{ copy.layers }} <span class="vv-meta">{{ copy.layersHint }}</span></h2>
        <div class="dn-layers">
          <div class="dn-layer" data-cur><ki-icon name="sprout" aria-hidden="true" /><div><b>{{ copy.thisWork }}</b><span>{{ copy.thisWorkLine }}</span></div></div>
          <button type="button" class="dn-layer" (click)="pages.showVoice()"><ki-icon name="feather" aria-hidden="true" /><div><b>{{ copy.voice }}</b><span>{{ voiceLine() }}</span></div><ki-icon class="go" name="chevron-right" aria-hidden="true" /></button>
          <button type="button" class="dn-layer" (click)="pages.showRules('caps')"><ki-icon name="book-marked" aria-hidden="true" /><div><b>{{ copy.craft }}</b><span>{{ copy.craftLine }}</span></div><ki-icon class="go" name="chevron-right" aria-hidden="true" /></button>
        </div>
      </section>
      <section class="dn-box" [attr.aria-label]="copy.dialsLabel">
        <h2 class="vv-doc-h2">{{ copy.dials }} <span class="vv-meta">{{ copy.dialsHint }}</span></h2>
        <div class="dn-dials">
          @for (dial of view().dials; track dial.name) {
            <vv-tone-dial [documentId]="documentId()" [tone]="view()" [dial]="dial" />
          }
        </div>
      </section>
    </div>
    <vv-tone-heads [workId]="workId()" [documentId]="documentId()" [tone]="view()" />
    <vv-tone-quotes [tone]="view()" />
    <vv-tone-lists [tone]="view()" />
    <vv-doc-notes [notes]="view().notes" />
  `,
  styleUrl: './doc-tone-view.css',
})
export class DocToneView {
  readonly workId = input.required<string>();
  readonly documentId = input.required<string>();
  /** What the engine read in the Tono for its view. */
  readonly view = input.required<ToneView>();
  /** When the document's last saved version was made, in seconds since 1970. */
  readonly updatedAt = input(0);
  protected readonly copy = es.toneView;
  protected readonly pages = inject(AuthorPages);
  private readonly openWork = inject(OpenWorkStore);
  private readonly space = inject(SpaceStore);
  protected readonly title = computed(() => this.openWork.work()?.title ?? '');
  protected readonly updated = computed(() => fill(this.copy.updated, { day: savedDay(this.updatedAt(), Date.now() / 1000) }));
  protected readonly voiceLine = computed(() => {
    const status = this.space.status();
    return fill(this.copy.voiceLine, { name: firstName(status?.kind === 'space' ? status.folder : '') });
  });
}
