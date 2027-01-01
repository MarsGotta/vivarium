// The open text: reading it, saving it, its pictures, its scenes and its versions.
import { call, listen, sendFile } from '../call';
import type {
  BlockEdit,
  BranchView,
  CommentAction,
  CommentCard,
  CommentEditState,
  CommentReceipt,
  CopyReceipt,
  NamedOutcome,
  OutsideChange,
  OutsideNotice,
  OutsidePassage,
  PartCoverReceipt,
  PartCoverView,
  PointOfView,
  PointOfViewReceipt,
  Resume,
  SaveReceipt,
  SceneAction,
  SceneList,
  SceneReceipt,
  TreeEdit,
  VersionList,
  VersionText,
} from '../bindings';

/**
 * Hands the engine the bytes of a file to copy in beside a document. The bytes travel as the raw body of the
 * request, and who it is for and what it was called as headers, so a film does not pass through JSON.
 * Resolves with the file's path relative to the document, as a link in it writes it.
 */
async function importMedia(workId: string | null, owner: string, name: string, bytes: Uint8Array): Promise<string> {
  return sendFile('import_media', { workId, owner, name }, bytes);
}

/** As `importMedia`, for a file of any format: it is only kept beside the document and linked, never opened. */
async function importAttachment(workId: string | null, owner: string, name: string, bytes: Uint8Array): Promise<string> {
  return sendFile('import_attachment', { workId, owner, name }, bytes);
}

/** Hands the engine the bytes of a picture for a part's header: copied in beside the part, in its folder of pictures. Resolves with its path relative to the part. */
async function importPartCover(workId: string, partId: string, name: string, bytes: Uint8Array): Promise<string> {
  return sendFile('import_part_cover', { workId, owner: partId, name }, bytes);
}

export const writing = {
  importMedia,
  importAttachment,
  importPartCover,
  setPartCover: (workId: string, branchId: string, path: string | null, base: string) => call<PartCoverReceipt>('set_part_cover', { workId, branchId, path, base }),
  describePartCover: (workId: string, branchId: string, alt: string, base: string) => call<PartCoverReceipt>('describe_part_cover', { workId, branchId, alt, base }),
  restorePartCover: (workId: string, branchId: string, cover: PartCoverView | null, base: string) => call<PartCoverReceipt>('restore_part_cover', { workId, branchId, cover, base }),
  // What changed in the open part since she approved it; null when no version keeps that text.
  approvedChanges: (workId: string, branchId: string) => call<OutsidePassage[] | null>('approved_changes', { workId, branchId }),
  // What opening the work offers to pick up: "Dónde estamos" and the branch whose file changed last. Nothing is opened.
  resume: (workId: string) => call<Resume>('resume', { workId }),
  /** The bytes a file attached beside a document weighs, by the path the document links it with. */
  attachmentSize: (workId: string | null, owner: string, link: string) => call<number>('attachment_size', { workId, owner, link }),
  openBranch: (workId: string, branchId: string) => call<BranchView>('open_branch', { workId, branchId }),
  /** The text in the editor where its file is now, once the work changed around it; null when no text of the work is open any more. */
  openText: (workId: string) => call<BranchView | null>('open_text', { workId }),
  // Reads the file as it is now without making it the open one: the version that came from outside.
  peekBranch: (workId: string, branchId: string) => call<BranchView>('peek_branch', { workId, branchId }),
  branchComments: (workId: string, branchId: string, revision: string) =>
    call<CommentCard[]>('branch_comments', { workId, branchId, revision }),
  // `base` is the editor's revision, or the outside revision the author chose to replace.
  saveBranch: (workId: string, branchId: string, blocks: readonly BlockEdit[], target: { base: string; keepMine?: boolean; review: CommentEditState }) =>
    call<SaveReceipt>('save_branch', { workId, branchId, blocks, base: target.base, keepMine: target.keepMine ?? false, review: target.review }),
  commentAction: (workId: string, branchId: string, revision: string, action: CommentAction) =>
    call<CommentReceipt>('comment_action', { workId, branchId, revision, action }),
  /** Records the branch as it is saved as a version with the author's name. */
  saveNamedVersion: (workId: string, branchId: string, name: string) =>
    call<NamedOutcome>('save_named_version', { workId, branchId, name }),
  /** Keeps what the author typed and has not saved as a version, without writing the file. */
  keepUnsavedText: (workId: string, branchId: string, blocks: BlockEdit[]) =>
    call<boolean>('keep_unsaved_text', { workId, branchId, blocks }),
  /** The words another program changed in a text, since the notice told of it. */
  outsidePassages: (workId: string, id: string) => call<OutsidePassage[]>('outside_passages', { workId, id }),
  /** Puts back what a text said before another program changed it; a missing one comes back to its place. */
  takeBackOutside: (workId: string, id: string) => call<void>('take_back_outside', { workId, id }),
  /** She looked at what other programs changed: only a new change is told again. */
  outsideSeen: (workId: string) => call<void>('outside_seen', { workId }),
  /** The tree of a work as its folder is now. */
  treeOnDisk: (workId: string) => call<TreeEdit>('tree_on_disk', { workId }),
  stillTyping: () => call<void>('still_typing', {}),
  branchVersions: (workId: string, branchId: string) => call<VersionList>('branch_versions', { workId, branchId }),
  // A version of the open branch as blocks, to be read without editing.
  versionText: (workId: string, branchId: string, versionId: string) => call<VersionText>('version_text', { workId, branchId, versionId }),
  // Puts a version's exact bytes back into the open branch's file and records the result as a new version.
  restoreVersion: (workId: string, branchId: string, versionId: string) => call<BranchView>('restore_version', { workId, branchId, versionId }),
  /** Calls `handler` each time the engine records a version in the author space. Returns how to stop. */
  onVersionsChanged: (handler: () => void): Promise<() => void> => listen('versions-changed', () => handler()),
  // Who tells the branch, and the front matter's point of view: a character root, or none.
  branchPointOfView: (workId: string, branchId: string) => call<PointOfView>('branch_point_of_view', { workId, branchId }),
  setBranchPointOfView: (workId: string, branchId: string, root: string | null, base: string) =>
    call<PointOfViewReceipt>('set_branch_point_of_view', { workId, branchId, root, base }),
  /** The scenes of every part of the work, and the kinds of scene its kit names. */
  workScenes: (workId: string) => call<SceneList>('work_scenes', { workId }),
  /** Gives scenes an id, starts a scene, joins two, or writes what the author says about one; the branch is read again after. */
  moveBlocks: (workId: string, move: { from: string; to: string; blockIds: string[]; base: string }) =>
    call<void>('move_blocks', { workId, ...move }),
  undoBlockMove: (workId: string, from: string, to: string) => call<void>('undo_block_move', { workId, from, to }),
  sceneAction: (workId: string, branchId: string, base: string, action: SceneAction) =>
    call<SceneReceipt>('scene_action', { workId, branchId, base, action }),
  copyPart: (workId: string, branchId: string) => call<CopyReceipt>('copy_part', { workId, branchId }),
  /** Calls `handler` each time the engine sees the open branch change on disk. Returns how to stop. */
  onBranchChangedOutside: (handler: (change: OutsideChange) => void): Promise<() => void> =>
    listen<OutsideChange>('branch-changed-outside', (event) => handler(event.payload)),
  /** Calls `handler` when other programs changed texts of the open work, once she has stopped writing. Returns how to stop. */
  onOutsideFiles: (handler: (notice: OutsideNotice) => void): Promise<() => void> =>
    listen<OutsideNotice>('outside-files', (event) => handler(event.payload)),

  onOutsideTakenBack: (handler: (workId: string, id: string) => void): Promise<() => void> =>
    listen<[string, string]>('outside-taken-back', (event) => handler(...event.payload)),
};
