// The roots of a work, their properties and their templates.
import { call, listen } from '../call';
import type {
  AdditionOptions,
  AdditionOutcome,
  AdditionRequest,
  AdditionSource,
  AdditionTarget,
  HoldsPreview,
  LinkRepairText,
  MapEdgeDetail,
  NewRelation,
  NewRootRequest,
  PartAddition,
  PropertyChange,
  RemovedProperty,
  RootCatalogue,
  RootContext,
  RootEdits,
  RootFact,
  RootFieldEdit,
  RootFill,
  RootKnowledge,
  RootMediaEdit,
  RootPageData,
  RootProperties,
  RootProposals,
  RootRelation,
  RootSummary,
  RootView,
  TemplatePlace,
  TemplatePropertyEdit,
  TemplateSwitch,
  TemplateView,
  UsedProperty,
} from '../bindings';

export const roots = {
  // «Añadir a una raíz».
  additionOptions: (workId: string, source: AdditionSource) => call<AdditionOptions>('addition_options', { workId, source }),
  additionTarget: (workId: string, rootId: string) => call<AdditionTarget>('addition_target', { workId, rootId }),
  addToRoot: (workId: string, request: AdditionRequest) => call<AdditionOutcome>('add_to_root', { workId, request }),
  createAdditionRoot: (workId: string, request: NewRootRequest) =>
    call<AdditionOutcome>('create_addition_root', { workId, request }),
  undoAddition: (workId: string, id: string) => call<void>('undo_addition', { workId, id }),
  partAdditions: (workId: string, document: string) => call<PartAddition[]>('part_additions', { workId, document }),
  rootFacts: (workId: string, rootId: string) => call<RootFact[]>('root_facts', { workId, rootId }),
  stopFill: () => call<void>('stop_fill'),
  /** The relationships a root belongs to, from their own files: no map is built. */
  rootRelations: (workId: string, rootId: string) => call<RootRelation[]>('root_relations', { workId, rootId }),
  // What one line of the map is made of, and how many scenes its two ends share.
  mapEdge: (workId: string, first: string, second: string) => call<MapEdgeDetail>('map_edge', { workId, first, second }),
  // A labelled link is kept in the front matter of the root it starts from.
  addLink: (workId: string, from: string, to: string, label: string) => call<void>('add_link', { workId, from, to, label }),
  changeLink: (workId: string, link: { readonly owner: string; readonly to: string; readonly label: string }, change: { readonly to: string | null; readonly label: string | null }) =>
    call<void>('change_link', { workId, owner: link.owner, to: link.to, label: link.label, newTo: change.to, newLabel: change.label }),
  removeLink: (workId: string, link: { readonly owner: string; readonly to: string; readonly label: string }) =>
    call<void>('remove_link', { workId, owner: link.owner, to: link.to, label: link.label }),
  // The links of a root that lead to a missing file, pointed at another root: `apply` false only says what would be written.
  repairLink: (workId: string, link: { readonly owner: string; readonly broken: string; readonly newRoot: string }, apply: boolean) =>
    call<LinkRepairText[]>('repair_link', { workId, owner: link.owner, broken: link.broken, newRoot: link.newRoot, apply }),
  // The map stops drawing a link in a root's text; the text keeps it.
  hideTextLink: (workId: string, owner: string, to: string) => call<void>('hide_text_link', { workId, owner, to }),
  dismissSuggestion: (workId: string, owner: string, to: string) => call<void>('dismiss_suggestion', { workId, owner, to }),
  changeRelationEnd: (workId: string, relation: string, old: string, replacement: string) =>
    call<void>('change_relation_end', { workId, relation, old, new: replacement }),
  changeRelationLabel: (workId: string, relation: string, label: string) => call<void>('change_relation_label', { workId, relation, label }),
  listRoots: (workId: string) => call<RootCatalogue>('list_roots', { workId }),
  openRoot: (workId: string, rootId: string) => call<RootView>('open_root', { workId, rootId }),
  /** A root as it reads now, without opening it: what a view inside a text shows. */
  peekRoot: (workId: string, rootId: string) => call<RootView>('peek_root', { workId, rootId }),
  setRootFields: (workId: string, rootId: string, base: string, fields: RootFieldEdit[]) =>
    call<RootView>('set_root_fields', { workId, rootId, base, fields }),
  createRoot: (workId: string, typeId: string, name: string, groupId: string | null) => call<RootView>('create_root', { workId, typeId, name, groupId }),
  renameRoot: (workId: string, rootId: string, base: string, name: string) => call<RootView>('rename_root', { workId, rootId, base, name }),
  createRelation: (workId: string, first: string, second: string, label: string) =>
    call<NewRelation>('create_relation', { workId, first, second, label }),
  /** Deletes a root over the revision the author saw: the file goes, the version history keeps a copy. */
  deleteRoot: (workId: string, rootId: string, base: string) => call<void>('delete_root', { workId, rootId, base }),
  deprecateRoot: (workId: string, rootId: string, base: string, replacement: string | null) =>
    call<RootView>('deprecate_root', { workId, rootId, base, replacement }),
  setRootContext: (workId: string, rootId: string, base: string, context: RootContext) =>
    call<RootView>('set_root_context', { workId, rootId, base, context }),
  /** Changes the picture, the cover or the gallery of a root: the file is already copied in beside it. */
  editRootMedia: (workId: string, rootId: string, base: string, edit: RootMediaEdit) =>
    call<RootView>('edit_root_media', { workId, rootId, base, edit }),
  reactivateRoot: (workId: string, rootId: string, base: string) => call<RootView>('reactivate_root', { workId, rootId, base }),
  setRootType: (workId: string, rootId: string, base: string, typeId: string) =>
    call<RootView>('set_root_type', { workId, rootId, base, typeId }),
  addTemplateProperty: (workId: string, id: string, edit: TemplatePropertyEdit) => call<void>('add_template_property', { workId, id, edit }),
  createConnectionRoot: (workId: string, rootId: string, base: string, withRoot: string) =>
    call<NewRelation>('create_connection_root', { workId, rootId, base, with: withRoot }),
  rootProperties: (workId: string, rootId: string) => call<RootProperties>('root_properties', { workId, rootId }),
  changeRootProperty: (workId: string, rootId: string, base: string, change: PropertyChange) =>
    call<RootProperties>('change_root_property', { workId, rootId, base, change }),
  rootPage: (workId: string, rootId: string) => call<RootPageData>('root_page', { workId, rootId }),
  usedProperties: (workId: string) => call<UsedProperty[]>('used_properties', { workId }),
  describeRoot: (workId: string, rootId: string, base: string, words: string) =>
    call<string>('describe_root', { workId, rootId, base, words }),
  removeRootProperty: (workId: string, rootId: string, base: string, name: string) =>
    call<RemovedProperty>('remove_root_property', { workId, rootId, base, name }),
  undoRootRemoval: (workId: string, undo: string) => call<void>('undo_root_removal', { workId, undo }),
  templates: (workId: string) => call<TemplateView[]>('templates', { workId }),
  createTemplate: (workId: string, title: string, group: string, from: string | null) =>
    call<string>('create_template', { workId, title, group, from }),
  renameTemplate: (workId: string, id: string, title: string, group: string) => call<void>('rename_template', { workId, id, title, group }),
  arrangeTemplate: (workId: string, id: string, places: TemplatePlace[]) => call<void>('arrange_template', { workId, id, places }),
  changeTemplateProperty: (workId: string, id: string, name: string, edit: TemplatePropertyEdit) =>
    call<number>('change_template_property', { workId, id, name, edit }),
  removeTemplateProperty: (workId: string, id: string, name: string) => call<void>('remove_template_property', { workId, id, name }),
  previewTemplateHolds: (workId: string, id: string, name: string, holds: string) =>
    call<HoldsPreview>('preview_template_holds', { workId, id, name, holds }),
  changeTemplateHolds: (workId: string, id: string, name: string, holds: string) =>
    call<void>('change_template_holds', { workId, id, name, holds }),
  deleteTemplate: (workId: string, id: string) => call<number>('delete_template', { workId, id }),
  resetTemplate: (workId: string, id: string) => call<void>('reset_template', { workId, id }),
  copyTemplate: (workId: string, id: string, toWorkId: string) => call<void>('copy_template', { workId, id, toWorkId }),
  undoTemplateChange: (workId: string) => call<void>('undo_template_change', { workId }),
  previewRootTemplate: (workId: string, rootId: string, id: string) =>
    call<TemplateSwitch>('preview_root_template', { workId, rootId, id }),
  changeRootTemplate: (workId: string, rootId: string, id: string) => call<void>('change_root_template', { workId, rootId, id }),
  fillRoot: (workId: string, typeId: string, name: string) => call<RootFill>('fill_root', { workId, typeId, name }),
  rootProposals: (workId: string, rootId: string) => call<RootProposals>('root_proposals', { workId, rootId }),
  rootKnowledge: (workId: string, rootId: string) => call<RootKnowledge[]>('root_knowledge', { workId, rootId }),
  createRootGroup: (workId: string, typeId: string, name: string) => call<void>('create_root_group', { workId, typeId, name }),
  reorderRoots: (workId: string, order: [string, string][]) =>
    call<RootSummary[]>('reorder_roots', { workId, order }),
  moveRootToGroup: (workId: string, root: Pick<RootSummary, 'typeId' | 'id'>, groupId: string, base: string) =>
    call<RootView>('move_root_to_group', { workId, typeId: root.typeId, rootId: root.id, groupId, base }),
  saveRoot: (workId: string, rootId: string, base: string, changes: RootEdits) =>
    call<RootView>('save_root', { workId, rootId, base, changes }),
  /** Calls `handler` when roots of `workId` were written and their list says nothing else: the revision each has now. */
  onRootsRevised: (handler: (workId: string, roots: [string, string][]) => void): Promise<() => void> =>
    listen<[string, [string, string][]]>('roots-revised', (event) => handler(...event.payload)),
  /** Calls `handler` when the list of the roots of `workId` says something else, whoever wrote it. */
  onRootsRelisted: (handler: (workId: string) => void): Promise<() => void> =>
    listen<string>('roots-relisted', (event) => handler(event.payload)),
  /** Calls `handler` with the revision Vivarium has left the file of the open root at, the page's own or another. Returns how to stop. */
  onRootWritten: (handler: (rootId: string, revision: string) => void): Promise<() => void> =>
    listen<[string, string]>('root-written', (event) => handler(...event.payload)),
};
