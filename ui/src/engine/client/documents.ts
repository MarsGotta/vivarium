// The documents of the space and of a work, the tone guide and the outline.
import { call, emit, listen } from '../call';
import type {
  BlockEdit,
  BranchMove,
  DocumentViewAction,
  DocumentViewData,
  DocumentViewReceipt,
  GuideViewAction,
  OutlineChange,
  OutlineMoveCheck,
  OutlineNaming,
  OutlinePerson,
  OutlineReceipt,
  OutlineReference,
  OutlineStructure,
  PracticeGuide,
  SaveReceipt,
  SpaceDocument,
  SpaceDocumentView,
} from '../bindings';

export const documents = {
  // The work in reading order for the Escaleta, and the words of its text that name a branch.
  outlineStructure: (workId: string) => call<OutlineStructure>('outline_structure', { workId }),
  outlineReferences: (workId: string, texts: string[]) =>
    call<OutlineReference[][]>('outline_references', { workId, texts }),
  /** The people a table cell of the Escaleta lists, as stretches to draw as links. */
  outlinePeople: (workId: string, texts: string[]) =>
    call<OutlinePerson[][]>('outline_people', { workId, texts }),
  practiceGuide: () => call<PracticeGuide>('practice_guide'),
  /** What the author practises now, read from the practice guide. */
  /** A document the author keeps in the space itself, outside any work: the practice guide or its log. */
  openSpaceDocument: (document: SpaceDocument) => call<SpaceDocumentView>('open_space_document', { document }),
  peekSpaceDocument: (document: SpaceDocument) => call<SpaceDocumentView>('peek_space_document', { document }),
  saveSpaceDocumentEdits: (document: SpaceDocument, edits: readonly BlockEdit[], base: string, keepMine: boolean) =>
    call<SaveReceipt>('save_space_document_edits', { document, edits, base, keepMine }),
  createSpaceDocument: (document: SpaceDocument) => call<SpaceDocumentView>('create_space_document', { document }),
  // The Vista of the work's documents and of the practice guide (P19): what each view shows, and «Decidir» or
  // «Descartar» on one paragraph of the open document, over the revision the editor is based on.
  documentView: (workId: string, documentId: string) => call<DocumentViewData>('document_view', { workId, documentId }),
  guideView: () => call<DocumentViewData>('guide_view'),
  documentViewAction: (workId: string, documentId: string, base: string, action: DocumentViewAction) =>
    call<DocumentViewReceipt>('document_view_action', { workId, documentId, base, action }),
  // The Escaleta's views (P19): what the work calls its outline, the author's own name for it, and whether a move on the
  // Tablero breaks the story's chronology, asked before it is made.
  outlineNaming: (workId: string) => call<OutlineNaming | null>('outline_naming', { workId }),
  setOutlineName: (workId: string, name: string | null) => call<OutlineNaming>('set_outline_name', { workId, name }),
  outlineMoveCheck: (workId: string, branchId: string, action: BranchMove) =>
    call<OutlineMoveCheck>('outline_move_check', { workId, branchId, action }),
  outlineChange: (workId: string, change: OutlineChange) => call<OutlineReceipt>('outline_change', { workId, change }),
  outlineUndo: (workId: string, token: string) => call<void>('outline_undo', { workId, token }),
  /** Ajustes renamed the work's outline: the main window names it so. */
  outlineRenamed: (workId: string, name: string) => emit('outline-renamed', { workId, name }),
  onOutlineRenamed: (handler: (renamed: { workId: string; name: string }) => void): Promise<() => void> =>
    listen<{ workId: string; name: string }>('outline-renamed', (event) => handler(event.payload)),
  /** «Dar por asentado» or ticking an item of the list before publishing, over the guide's bytes the view was read from. */
  guideViewAction: (base: string, action: GuideViewAction) => call<DocumentViewReceipt>('guide_view_action', { base, action }),
};
