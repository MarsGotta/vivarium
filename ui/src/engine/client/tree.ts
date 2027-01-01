// The tree of a work: its branches, its levels and its folders.
import { call } from '../call';
import type {
  AddOption,
  AddedBranch,
  BranchMove,
  DeletedFile,
  MovedBranch,
  Preparation,
  SpeciesLevel,
  SpeciesView,
  TreeEdit,
  TypeInfo,
  WorkTypes,
} from '../bindings';

export const tree = {
  addOptions: (workId: string, aroundId: string | null) => call<AddOption[]>('add_options', { workId, aroundId }),
  moveBranch: (workId: string, branchId: string, action: BranchMove) =>
    call<MovedBranch>('move_branch', { workId, branchId, action }),
  /** Gives a branch a name of the author's own; no name takes it away. */
  renameBranch: (workId: string, branchId: string, name: string | null) =>
    call<TreeEdit>('rename_branch', { workId, branchId, name }),
  /** Takes a branch that is not published out of the tree: its file stays where it is. */
  archiveBranch: (workId: string, branchId: string) => call<TreeEdit>('archive_branch', { workId, branchId }),
  /** Deletes a branch that is not published, and what it holds: the version history keeps a copy. */
  deleteBranch: (workId: string, branchId: string) => call<TreeEdit>('delete_branch', { workId, branchId }),
  /** Gives a branch another type, or none: only its `x-vivarium-level` line changes. */
  setBranchType: (workId: string, branchId: string, typeId: string | null) =>
    call<TreeEdit>('set_branch_type', { workId, branchId, typeId }),
  /** The types the work's branches may have, the kit's and its own. */
  workTypes: (workId: string) => call<WorkTypes>('work_types', { workId }),
  undoLevel: (workId: string) => call<SpeciesView>('undo_level', { workId }),
  addLevel: (workId: string, level: SpeciesLevel) => call<SpeciesView>('add_level', { workId, level }),
  removeLevel: (workId: string, levelId: string, noteTitle: string) => call<SpeciesView>('remove_level', { workId, levelId, noteTitle }),
  saveWorkType: (workId: string, info: TypeInfo) => call<WorkTypes>('save_work_type', { workId, info }),
  removeWorkType: (workId: string, typeId: string) => call<WorkTypes>('remove_work_type', { workId, typeId }),
  restoreBranch: (workId: string, branchId: string) => call<TreeEdit>('restore_branch', { workId, branchId }),
  /** The branches and roots the author deleted, which the version history can give back. */
  deletedFiles: (workId: string) => call<DeletedFile[]>('deleted_files', { workId }),
  /** Brings a deleted branch or root back to its old path, as a new file; refused when something is there now. */
  restoreDeleted: (workId: string, id: string) => call<TreeEdit>('restore_deleted', { workId, id }),
  branchPreparation: (workId: string, branchId: string) =>
    call<Preparation | null>('branch_preparation', { workId, branchId }),
  addBranch: (workId: string, parentId: string | null, level: string | null) => call<AddedBranch>('add_branch', { workId, parentId, level }),
};
