// What goes out, when, and as what files.
import { call } from '../call';
import type {
  BlockEdit,
  BookChange,
  BookChoice,
  BookReceipt,
  BookSummary,
  CommentEditState,
  CopyReceipt,
  Deliveries,
  DeliveryMove,
  OutputsReceipt,
  PlannedReceipt,
  PublicationChange,
  PublishInfo,
  PublishReceipt,
  StateReceipt,
  Undoable,
  UnlockReceipt,
} from '../bindings';

export const publishing = {
  copyForPublishing: (workId: string, branchId: string, revision: string) =>
    call<CopyReceipt>('copy_for_publishing', { workId, branchId, revision }),
  // The branch's front matter gets the planned day, or loses its line: nothing else is written.
  setBranchPlanned: (workId: string, branchId: string, planned: string | null, base: string) =>
    call<PlannedReceipt>('set_branch_planned', { workId, branchId, planned, base }),
  // The part's publication state, in its own front matter: draft, approved or scheduled for a day.
  setBranchState: (workId: string, branchId: string, change: PublicationChange, base: string) =>
    call<StateReceipt>('set_branch_state', { workId, branchId, change, base }),
  /** Unlocks approved or published text for this opening of the part; the engine records it first. */
  unlockBranch: (workId: string, branchId: string) => call<UnlockReceipt>('unlock_branch', { workId, branchId }),
  /** The publishable parts as Entregas shows them, in the order they are published. */
  deliveries: (workId: string) => call<Deliveries>('deliveries', { workId }),
  /** Days, approvals and publications from Entregas: all of them or none, with what takes them back. */
  changeDeliveries: (workId: string, moves: DeliveryMove[]) => call<Undoable>('change_deliveries', { workId, moves }),
  takeBack: (workId: string, token: string) => call<void>('take_back', { workId, token }),
  /** The folder the author chose for the work's outputs, when she chose one. */
  outputsFolder: (workId: string) => call<string | null>('outputs_folder', { workId }),
  /** Asks the author for the outputs folder with the system's panel; null when she closes it. */
  chooseOutputsFolder: (workId: string) => call<string | null>('choose_outputs_folder', { workId }),
  /** Writes the HTML and the PDF of the saved, open part to the outputs folder. */
  writeOutputs: (workId: string, branchId: string, revision: string) =>
    call<OutputsReceipt>('write_outputs', { workId, branchId, revision }),
  /** What publishing the whole work would take and leave. */
  bookSummary: (workId: string) => call<BookSummary>('book_summary', { workId }),
  bookChanges: (workId: string) => call<BookChange[]>('book_changes', { workId }),
  /** Writes the HTML and the PDF of the whole work to the outputs folder. */
  saveBook: (workId: string, choice: BookChoice) => call<BookReceipt>('save_book', { workId, choice }),
  /** Stops the saving under way, which then writes nothing. */
  cancelBook: () => call<void>('cancel_book'),
  /** Records that the author published the work today. */
  markBookPublished: (workId: string) => call<void>('mark_book_published', { workId }),
  publishInfo: (workId: string, branchId: string) => call<PublishInfo>('publish_info', { workId, branchId }),
  publishBranch: (workId: string, branchId: string, target: { edits: readonly BlockEdit[] | null; base: string; review: CommentEditState | null }) =>
    call<PublishReceipt>('publish_branch', { workId, branchId, blocks: target.edits, base: target.base, review: target.review }),
};
