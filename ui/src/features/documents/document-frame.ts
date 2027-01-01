import { ChangeDetectionStrategy, Component, afterRenderEffect, computed, effect, inject, input, linkedSignal, resource, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import type { DocumentKind, DocumentViewData, GenericView } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { DocumentViewsStore } from '../../state/documents/document-views.store';
import { OutlineViewsStore } from '../../state/documents/outline-views.store';
import type { ParagraphWriter } from '../../editor/prose-paragraph';
import type { ParagraphPlace } from '../../rules/writing/held-paragraph';
import { type OpenParagraph, PARAGRAPH_HOST, type ParagraphHost, type ViewParagraphs } from '../../state/writing/paragraph-host';
import { PracticeStore } from '../../state/voice/practice.store';
import { EditorSessionStore, type Loaded } from '../../state/writing/editor-session.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';
import { DocGuideView } from './doc-guide-view';
import { DocOutlineView } from './doc-outline-view';
import { DocToneView } from './doc-tone-view';
import { DocWhereView } from './doc-where-view';
import { DocZeedView } from './doc-zeed-view';
import { VIEW_MARKS, type ViewMarksPlace } from './view-marks';
import type { ViewDocument } from '../../engine/bindings';
import type { SkeletonShape } from '../../rules/skeletons';
import { Wait } from '../../shared/wait';

/** Which document a frame shows: one of the work's, or the practice guide of the author space. */
export type FramedDocument = DocumentKind | 'guide';

/**
 * The documents whose view draws its own head (its eyebrow, title and date): the editor's heading steps aside for them. Dónde
 * estamos draws its own line and its day, as DocDonde does, the Escaleta its name and numbers, as DocEscaleta does, and the
 * Tono its line and «Cómo suena …», as DocTono does (P19).
 */
const OWN_HEAD: ReadonlySet<FramedDocument> = new Set<FramedDocument>(['zeed', 'whereWeAre', 'outline', 'tone']);

/** What the engine read for the view, and the reading of the document it numbers its paragraphs by. */
interface ReadView {
  read: DocumentViewData;
  from: Loaded | number | null;
}

/** Whether a document's Vista draws its own head, so that the editor's heading is not shown above it. */
export function viewDrawsHead(kind: FramedDocument): boolean {
  return OWN_HEAD.has(kind);
}

/**
 * The Vista of a document (P19): it reads what the engine recognises in the text and hands it to the document's own view —
 * the Semilla's, or, until each is built, the Tono's, the Escaleta's, Dónde estamos's and the guide's — which ends with
 * «Sin clasificar». It reads again each time the text is saved. The paragraphs a view edits in place go through `host`, the editor
 * that holds the document under the view: the workspace's by default.
 */
const SHAPES: Partial<Record<FramedDocument, SkeletonShape>> = { outline: 'outline', whereWeAre: 'today' };

@Component({
  selector: 'vv-document-frame',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, DocZeedView, DocToneView, DocOutlineView, DocWhereView, DocGuideView, Wait],
  providers: [
    {
      provide: PARAGRAPH_HOST,
      useFactory: (): ViewParagraphs => {
        const frame = inject(DocumentFrame);
        return {
          block: (id) => frame.paragraphs().block(id),
          blocks: () => frame.paragraphs().blocks(),
          document: () => JSON.stringify(frame.prepared()),
          open: (place, writer) => frame.openParagraph(place, writer),
          editable: () => frame.seen()() && frame.paragraphs().editable(),
          seen: () => frame.seen(),
          free: () => frame.free,
        };
      },
    },
    {
      // «Preparar para la vista» stands in the view, right above its «Sin clasificar» (or at the end of a view with none of its own).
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
      <vv-wait [shape]="shape()" [label]="copy.loading" (retry)="reload()" />
    }
  `,
  styles: `
    :host { display: block; }
    :host(.fills) { display: flex; flex-direction: column; flex: 1 1 0; min-height: 0; }
    .state { display: flex; align-items: center; gap: 8px; margin: 0; }
    /* A view that fills the pane keeps its own air; what waits or fails in its place, the same. */
    :host(.fills) .state { padding: 22px 32px; }
    vv-wait[data-shape='today'] { box-sizing: border-box; width: 100%; max-width: 1104px; margin: 0 auto; padding: 22px 32px; }
  `,
  host: { '[class.fills]': "shape() === 'board' || kind() === 'whereWeAre'" },
})
export class DocumentFrame {
  /** The work the document belongs to; null for the practice guide. */
  readonly workId = input<string | null>(null);
  readonly documentId = input.required<string>();
  readonly kind = input.required<FramedDocument>();
  /** The editor that holds the document, for the paragraphs edited in place; the workspace's when none is given. */
  readonly host = input<ParagraphHost | null>(null);
  protected readonly copy = es.docViews;
  /** The gap has the shape of the document that comes, in the view the author left it in. */
  protected readonly shape = computed<SkeletonShape>(() => (this.onBoard() ? 'board' : (SHAPES[this.kind()] ?? 'document')));
  private readonly engine = inject(Engine);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly practice = inject(PracticeStore);
  private readonly views = inject(DocumentViewsStore);
  private readonly outlines = inject(OutlineViewsStore);
  private readonly onBoard = computed(() => this.kind() === 'outline' && this.outlines.mode(this.workId() ?? '') === 'tablero');
  private readonly tick = signal(0);
  protected readonly paragraphs = computed(() => this.host() ?? this.views.workParagraphs);

  /** A paragraph is being written in place: what is saved meanwhile is read once it closes, so that nothing moves under the author. */
  private readonly writing = signal(false);
  /** The save that closes a paragraph written in place, while it is on its way. */
  free: Promise<void> = Promise.resolve();
  /** What the view is read again for: the document read or saved, held as it was while a paragraph is written in place. */
  private readonly saved = linkedSignal<{ writing: boolean; from: Loaded | number | null; key: string }, { from: Loaded | number | null; key: string }>({
    source: () => {
      const writing = this.writing();
      if (this.kind() === 'guide') return { writing, from: this.practice.loadSerial(), key: this.practice.view()?.revision ?? '' };
      return { writing, from: this.session.loaded(), key: String(this.session.savedSerial()) };
    },
    computation: ({ writing, from, key }, before) => (writing && before ? before.value : { from, key }),
  });

  protected readonly data = resource({
    params: () => {
      const tick = this.tick();
      const { from, key } = this.saved();
      if (this.kind() === 'guide') return { guide: true, workId: '', documentId: '', key, from, tick };
      const workId = this.workId();
      if (!workId || from === null || typeof from === 'number' || from.view.id !== this.documentId()) return undefined;
      // The Escaleta draws the tree too: a branch moved or added reads it again (P19).
      const tree = this.kind() === 'outline' ? this.openWork.work()?.nodes : null;
      return { guide: false, workId, documentId: this.documentId(), key, from, tree, tick };
    },
    loader: async ({ params }) => {
      const read = await (params.guide ? this.engine.guideView() : this.engine.documentView(params.workId, params.documentId));
      return { read, from: params.from };
    },
  });
  /** What was read last stays on screen while the same document is read again after a save; another document starts empty. */
  protected readonly shown = linkedSignal<{ now: ReadView | null; id: string }, { data: DocumentViewData | null; from: Loaded | number | null; id: string }>({
    source: () => ({ now: this.data.hasValue() ? this.data.value() : null, id: `${this.kind()}|${this.documentId()}` }),
    computation: ({ now, id }, before) => {
      if (now) return { data: now.read, from: now.from, id };
      return before?.value.id === id ? before.value : { data: null, from: null, id };
    },
  });
  /** What is on the screen: what was read, once it was drawn. */
  private drawn: { data: DocumentViewData | null; from: Loaded | number | null } = { data: null, from: null };

  constructor() {
    afterRenderEffect(() => {
      this.drawn = this.shown();
    });
    // The bar offers the outline's two views only when the work's kit draws them.
    effect(() => {
      const workId = this.workId();
      if (!workId || this.kind() !== 'outline' || !this.shown().data) return;
      const outline = this.outline();
      this.outlines.setDrawn(workId, outline !== null);
      if (outline) this.outlines.setStationNoun(workId, outline.stationType.noun);
    });
  }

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
  /** How many paragraphs the view leaves under «Sin clasificar». */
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

  /** Whether the ids on the screen now still name the paragraphs the document's editor holds by them, each time it is asked. */
  seen(): () => boolean {
    const { data, from } = this.drawn;
    if (!data) return () => false;
    if (this.kind() === 'guide') return () => from === this.practice.loadSerial() && this.practice.heldSinceRead(data.revision);
    return () => from !== null && from === this.session.loaded() && from.heldSinceRead(data.revision);
  }

  openParagraph(place: ParagraphPlace, writer: ParagraphWriter): OpenParagraph | null {
    const open = this.seen()() ? this.paragraphs().open(place, writer) : null;
    if (!open) return null;
    this.writing.set(true);
    let close = (): void => undefined;
    const closed = new Promise<void>((resolve) => { close = resolve; });
    return {
      write: (words) => open.write(words),
      save: () => {
        const saving = open.save();
        // Saved, it closes, and only then can another one open.
        this.free = saving.then((saved) => (saved ? closed : undefined), () => undefined);
        return saving;
      },
      close: () => {
        open.close();
        this.writing.set(false);
        close();
      },
    };
  }
}
