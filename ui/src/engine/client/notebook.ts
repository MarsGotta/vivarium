// The Cuaderno: its notes and the decisions of the plot.
import { call } from '../call';
import type {
  BlockEdit,
  DecisionMark,
  DecisionReport,
  MarkedEntry,
  NoteDraft,
  NotePage,
  Notebook,
  NotebookEdit,
  NotebookEntry,
  RetiredFinding,
  RetiredPlace,
} from '../bindings';

export const notebook = {
  notebook: (workId: string) => call<Notebook>('notebook', { workId }),
  knowledgeView: (workId: string) => call<NotebookEntry[]>('knowledge_view', { workId }),
  /** Takes an old note out of the notebook: its file goes, a copy stays in the versions. */
  deleteNotebookEntry: (workId: string, id: string, base: string) =>
    call<void>('delete_notebook_entry', { workId, id, base }),
  createNotebookEntry: (workId: string, kind: string, title: string, about: string | null) =>
    call<NotebookEntry>('create_notebook_entry', { workId, kind, title, about }),
  readNote: (workId: string, id: string) => call<NotePage>('read_note', { workId, id }),
  createNote: (workId: string, title: string, edits: readonly BlockEdit[]) => call<NotePage>('create_note', { workId, title, edits }),
  saveNote: (workId: string, id: string, draft: NoteDraft) => call<NotebookEntry>('save_note', { workId, id, draft }),
  keepBothNotes: (workId: string, id: string, draft: NoteDraft) => call<boolean>('keep_both_notes', { workId, id, draft }),
  decisionReport: (workId: string, decisionId: string) => call<DecisionReport>('decision_report', { workId, decisionId }),
  branchRetired: (workId: string, branchId: string) => call<RetiredFinding[]>('branch_retired', { workId, branchId }),
  /** Every text of the work that still tells a version a decision replaced, by document. */
  retiredEverywhere: (workId: string) => call<RetiredPlace[]>('retired_everywhere', { workId }),
  editNotebookEntry: (workId: string, id: string, base: string, edit: NotebookEdit) =>
    call<MarkedEntry>('edit_notebook_entry', { workId, id, base, edit }),
  markDecision: (workId: string, id: string, base: string, mark: DecisionMark) =>
    call<MarkedEntry>('mark_decision', { workId, id, base, mark }),
  writeDownDecision: (workId: string, text: string) => call<MarkedEntry>('write_down_decision', { workId, text }),
};
