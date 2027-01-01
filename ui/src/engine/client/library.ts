// The author space: its works, its settings and how it looks.
import { call, emit, listen } from '../call';
import type {
  Appearance,
  ComeIn,
  CreatedTree,
  FolderOffer,
  FolderPreview,
  LayoutSettings,
  LibraryOrder,
  ModelSettings,
  NewTreeOptions,
  PickedFolder,
  RevealTarget,
  SpaceChoice,
  SpaceStatus,
  SpeciesEdit,
  SpeciesView,
  TextSettings,
  TreeDraft,
  TreeReply,
  TreeState,
  WorkView,
} from '../bindings';

/** What the main window says to Settings when it is asked for another author space; «unsaved», when something in it could not be saved. */
export type ChangeSpaceAnswer = 'changed' | 'notASpace' | 'unsaved' | 'failed';

export const library = {
  defaultAuthorFolder: () => call<string | null>('default_author_folder'),
  pickAuthorFolder: () => call<string | null>('pick_author_folder'),
  previewSpace: (folder: string) => call<FolderPreview>('preview_space', { folder }),
  chooseSpace: (choice: SpaceChoice) => call<SpaceStatus>('choose_space', { choice }),
  createSpaceHere: () => call<SpaceStatus>('create_space_here'),
  locateMissingWork: (id: string, folder: string) => call<void>('locate_missing_work', { id, folder }),
  forgetMissingWork: (id: string) => call<void>('forget_missing_work', { id }),
  // How the library is ordered, after choosing `next`.
  libraryOrder: (next: LibraryOrder | null) => call<LibraryOrder>('library_order', { next }),
  setTreeState: (id: string, state: TreeState | null) => call<SpaceStatus>('set_tree_state', { id, state }),
  // `on` is the day it was put away, when that is taken back.
  archiveTree: (id: string, archived: boolean, on: string | null) => call<SpaceStatus>('archive_tree', { id, archived, on }),
  renameTree: (id: string, name: string) => call<SpaceStatus>('rename_tree', { id, name }),
  // The whole folder goes to the Mac's Trash, or none of it does.
  trashTree: (id: string) => call<SpaceStatus>('trash_tree', { id }),
  restoreTrashedTree: () => call<SpaceStatus>('restore_trashed_tree'),
  // The folders of the space that are not in the library, what they hold and what can be done with them.
  folderOffers: () => call<FolderOffer[]>('folder_offers'),
  lookAtFolder: (folder: string) => call<PickedFolder>('look_at_folder', { folder }),
  bringFolder: (folder: string, how: ComeIn) => call<FolderOffer>('bring_folder', { folder, how }),
  addTree: (folder: string) => call<SpaceStatus>('add_tree', { folder }),
  startVersions: () => call<SpaceStatus>('start_versions'),
  declineVersions: () => call<SpaceStatus>('decline_versions'),
  newTreeOptions: () => call<NewTreeOptions>('new_tree_options'),
  saveTreeDraft: (draft: TreeDraft) => call<void>('save_tree_draft', { draft }),
  discardTreeDraft: (id: string) => call<void>('discard_tree_draft', { id }),
  discussTree: (draft: TreeDraft, question: string) => call<TreeReply>('discuss_tree', { draft, question }),
  stopTreeReply: () => call<void>('stop_tree_reply'),
  createTree: (draft: TreeDraft) => call<CreatedTree>('create_tree', { draft }),
  spaceStatus: () => call<SpaceStatus>('space_status'),
  openWork: (workId: string) => call<WorkView>('open_work', { workId }),
  closeWork: () => call<void>('close_work'),
  species: (workId: string) => call<SpeciesView>('species', { workId }),
  setSpecies: (workId: string, edit: SpeciesEdit) => call<SpeciesView>('set_species', { workId, edit }),
  /** The appearance the space is shown in, or the one it is changed to. */
  appearance: (next: Appearance | null = null) => call<Appearance>('appearance', { next }),
  /** Calls `handler` each time the space's appearance is chosen, in this window or another. Returns how to stop. */
  onAppearanceChanged: (handler: (appearance: Appearance) => void): Promise<() => void> =>
    listen<Appearance>('appearance-changed', (event) => handler(event.payload)),
  openWorkId: () => call<string | null>('open_work_id'),
  /** The model of each task and the models that are connected now. */
  models: (workId: string | null) => call<ModelSettings>('models', { workId }),
  /** How the text looks, or what it is changed to. */
  textSettings: (next: TextSettings | null = null) => call<TextSettings>('text_settings', { next }),
  /** Calls `handler` each time the text's look is chosen, in this window or another. Returns how to stop. */
  onTextChanged: (handler: (text: TextSettings) => void): Promise<() => void> =>
    listen<TextSettings>('text-changed', (event) => handler(event.payload)),
  /** The blocks the author inserted last, the newest first; with `used`, the one they have just inserted is put in front. */
  recentBlocks: (used: string | null = null) => call<string[]>('recent_blocks', { used }),
  /** The widths of the workspace's side columns, or what they are changed to. */
  layoutSettings: (next: LayoutSettings | null = null) => call<LayoutSettings>('layout_settings', { next }),
  spaceFolder: () => call<string>('space_folder'),
  keepsVersions: () => call<boolean>('keeps_versions'),
  /** Shows what the target names in the Finder. The engine resolves the path: the UI names the target and never builds one. */
  revealInFinder: (target: RevealTarget) => call<void>('reveal_in_finder', { target }),
  /** Opens what the target names in the program the Mac assigns to it. */
  openInDefaultApp: (target: RevealTarget) => call<void>('open_in_default_app', { target }),
  /** Opens another folder as the author space; one that is not a space leaves everything as it was. */
  changeSpace: (folder: string) => call<SpaceStatus>('change_space', { folder }),
  /** Asks the main window, which has what is open, to go to the space at `folder`. Resolves to how it went. */
  askToChangeSpace: async (folder: string): Promise<ChangeSpaceAnswer> => {
    let tell: (answer: ChangeSpaceAnswer) => void = () => undefined;
    const answer = new Promise<ChangeSpaceAnswer>((resolve) => { tell = resolve; });
    const stop = await listen<ChangeSpaceAnswer>('change-space-answer', (event) => tell(event.payload));
    await emit('change-space', folder);
    return answer.finally(stop);
  },
  /** Calls `handler` each time Settings asks the main window for another author space. Returns how to stop. */
  onChangeSpaceRequest: (handler: (folder: string) => void): Promise<() => void> =>
    listen<string>('change-space', (event) => handler(event.payload)),
  answerChangeSpace: (answer: ChangeSpaceAnswer) => emit('change-space-answer', answer),
  /** Calls `handler` each time another folder becomes the author space. Returns how to stop. */
  onSpaceChanged: (handler: () => void): Promise<() => void> => listen('space-changed', () => handler()),
  /** The views whose explanation the author has seen, after adding `seen` or taking back `again`. */
  howTos: (seen: string | null = null, again: string | null = null) => call<string[]>('how_tos', { seen, again }),
};
