import { ChangeDetectionStrategy, Component, computed, inject, input, linkedSignal, resource, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import type { DocumentKind, DocumentViewData, GenericView } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { DocumentViewsStore } from '../../state/document-views.store';
import { PARAGRAPH_HOST, type ParagraphHost } from '../../state/paragraph-host';
import { PracticeStore } from '../../state/practice.store';
import { WorkStore } from '../../state/work.store';
import { DocGuideView } from './doc-guide-view';
import { DocOutlineView } from './doc-outline-view';
import { DocToneView } from './doc-tone-view';
import { DocWhereView } from './doc-where-view';
import { DocZeedView } from './doc-zeed-view';
import { VIEW_MARKS, type ViewMarksPlace } from './view-marks';
import type { ViewDocument } from '../../engine/bindings';

/** Which document a frame shows: one of the work's, or the practice guide of the author space. */
export type FramedDocument = DocumentKind | 'guide';

/**
 * The documents whose view draws its own head (its eyebrow, title and date): the editor's heading steps aside for them. Dónde
 * estamos draws its own line and its day, as DocDonde does, the Escaleta its name and numbers, as DocEscaleta does, and the
 * Tono its line and «Cómo suena …», as DocTono does (P19).
 */
const OWN_HEAD: ReadonlySet<FramedDocument> = new Set<FramedDocument>(['zeed', 'whereWeAre', 'outline', 'tone']);

/** Whether a document's Vista draws its own head, so that the editor's heading is not shown above it. */
export function viewDrawsHead(kind: FramedDocument): boolean {
  return OWN_HEAD.has(kind);
}

/**
 * The Vista of a document (P19): it reads what the engine recognises in the text and hands it to the document's own view —
 * the Semilla's, or, until each is built, the Tono's, the Escaleta's, Dónde estamos's and the guide's — which ends with
 * «Notas». It reads again each time the text is saved. The paragraphs a view edits in place go through `host`, the editor
 * that holds the document under the view: the workspace's by default.
 */
@Component({
  selector: 'vv-document-frame',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, DocZeedView, DocToneView, DocOutlineView, DocWhereView, DocGuideView],
  providers: [
    {
      provide: PARAGRAPH_HOST,
      useFactory: (): ParagraphHost => {
        const frame = inject(DocumentFrame);
        return {
          block: (id) => frame.paragraphs().block(id),
          put: (blocks, at) => frame.paragraphs().put(blocks, at),
          editable: () => frame.paragraphs().editable(),
        };
      },
    },
    {
      // «Preparar para la vista» stands in the view, right above its «Notas» (or at the end of a view with none of its own).
      provide: VIEW_MARKS,
      useFactory: (): ViewMarksPlace => {
        const frame = inject(DocumentFrame);
        return { document: frame.prepared, notes: frame.notesCount, accepted: () => frame.reload() };
      },
    },
  ],
  template: `
    @if (shown().data; as data) {
      @switch (kind()) {
        @case ('zeed') {
          @if (zeed(); as zeed) {
            <vv-doc-zeed-view [workId]="workId() ?? ''" [documentId]="documentId()" [zeed]="zeed" [updatedAt]="data.updatedAt" />
          }
        }
        @case ('tone') {
          @if (tone(); as tone) {
            <vv-doc-tone-view [workId]="workId() ?? ''" [documentId]="documentId()" [view]="tone" [updatedAt]="data.updatedAt" />
          }
        }
        @case ('outline') {
          <vv-doc-outline-view [workId]="workId() ?? ''" [documentId]="documentId()" [view]="generic()" [updatedAt]="data.updatedAt" [outline]="outline()" />
        }
        @case ('whereWeAre') {
          <vv-doc-where-view [workId]="workId() ?? ''" [documentId]="documentId()" [view]="generic()" [updatedAt]="data.updatedAt" />
        }
        @case ('guide') {
          @if (guide(); as guide) {
            <vv-doc-guide-view [view]="guide" [updatedAt]="data.updatedAt" [revision]="data.revision" />
          }
        }
      }
    } @else if (data.error()) {
      <div class="state" role="status">
        <p class="vv-meta">{{ copy.failed }}</p>
        <ki-button variant="quaternary" size="sm" (click)="reload()">{{ copy.retry }}</ki-button>
      </div>
    } @else {
      <p class="vv-meta state" role="status">{{ copy.loading }}</p>
    }
  `,
  styles: `
    :host { display: block; }
    .state { display: flex; align-items: center; gap: 8px; margin: 0; }
  `,
})
export class DocumentFrame {
  /** The work the document belongs to; null for the practice guide. */
  readonly workId = input<string | null>(null);
  readonly documentId = input.required<string>();
  readonly kind = input.required<FramedDocument>();
  /** The editor that holds the document, for the paragraphs edited in place; the workspace's when none is given. */
  readonly host = input<ParagraphHost | null>(null);
  protected readonly copy = es.docViews;
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly practice = inject(PracticeStore);
  private readonly views = inject(DocumentViewsStore);
  private readonly tick = signal(0);
  protected readonly paragraphs = computed(() => this.host() ?? this.views.workParagraphs);

  protected readonly data = resource({
    params: () => {
      const tick = this.tick();
      if (this.kind() === 'guide') return { guide: true, workId: '', documentId: '', key: `${this.practice.view()?.revision ?? ''}|${this.practice.loadSerial()}`, tick };
      const workId = this.workId();
      const loaded = this.work.loaded();
      if (!workId || loaded?.view.id !== this.documentId()) return undefined;
      // The Escaleta draws the tree too: a branch moved or added reads it again (P19).
      const tree = this.kind() === 'outline' ? this.work.work()?.nodes : null;
      return { guide: false, workId, documentId: this.documentId(), key: `${loaded.view.revision}|${this.work.savedRevision()}`, loaded, tree, tick };
    },
    loader: ({ params }) => (params.guide ? this.engine.guideView() : this.engine.documentView(params.workId, params.documentId)),
  });
  /** What was read last stays on screen while the same document is read again after a save; another document starts empty. */
  protected readonly shown = linkedSignal<{ read: DocumentViewData | undefined; id: string }, { data: DocumentViewData | null; id: string }>({
    source: () => ({ read: this.data.hasValue() ? this.data.value() : undefined, id: `${this.kind()}|${this.documentId()}` }),
    computation: ({ read, id }, before) => ({ data: read ?? (before?.value.id === id ? before.value.data : null), id }),
  });
  protected readonly zeed = computed(() => {
    const view = this.shown().data?.view;
    return view?.kind === 'zeed' ? view.zeed : null;
  });
  protected readonly tone = computed(() => {
    const view = this.shown().data?.view;
    return view?.kind === 'tone' ? view.tone : null;
  });
  protected readonly guide = computed(() => {
    const view = this.shown().data?.view;
    return view?.kind === 'guide' ? view.guide : null;
  });
  protected readonly generic = computed((): GenericView => {
    const view = this.shown().data?.view;
    return view && (view.kind === 'outline' || view.kind === 'whereWeAre') ? view.view : { cards: [], notes: [] };
  });

  /** The Escaleta's Recorrido and Tablero, when the work's kit has an outline. */
  protected readonly outline = computed(() => {
    const view = this.shown().data?.view;
    return view?.kind === 'outline' ? (view.outline ?? null) : null;
  });

  /** The document «Preparar para la vista» works on: the guide of the space, or this document of the work. */
  readonly prepared = computed((): ViewDocument | null => {
    if (this.kind() === 'guide') return { kind: 'practiceGuide' };
    const workId = this.workId();
    return workId ? { kind: 'work', workId, id: this.documentId() } : null;
  });
  /** How many paragraphs the view leaves under «Notas». */
  readonly notesCount = computed(() => {
    const view = this.shown().data?.view;
    if (!view) return null;
    switch (view.kind) {
      case 'zeed':
        return view.zeed.notes.length;
      case 'tone':
        return view.tone.notes.length;
      case 'guide':
        return view.guide.notes.length;
      default:
        return view.view.notes.length;
    }
  });

  reload(): void {
    this.tick.update((value) => value + 1);
  }
}
