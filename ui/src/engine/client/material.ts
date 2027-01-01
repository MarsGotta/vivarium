// The Material and the canon.
import { call, sendFiles } from '../call';
import type { CanonDocument, CanonDocumentView, CanonSearch, CanonSearchQuery, MaterialPreview, MaterialUse, ReviewStage, VersionList } from '../bindings';

export const material = {
  // The work's canon: transcripts and sources, by who said what to whom and where.
  canonDocuments: (workId: string) => call<CanonDocument[]>('canon_documents', { workId }),
  canonDocument: (workId: string, document: string) => call<CanonDocumentView>('canon_document', { workId, document }),
  canonSearch: (workId: string, query: CanonSearchQuery) => call<CanonSearch>('canon_search', { workId, query }),
  rootCanon: (workId: string, rootId: string) => call<CanonSearch>('root_canon', { workId, rootId }),
  previewMaterial: (file: File) => sendFiles<MaterialPreview>('preview_material', [[file.name, file]]),
  addMaterial: (workId: string, name: string, file: File) => sendFiles<string>('add_material', [[name, file]], { workId }),
  /** Several pictures as one thing: all of them, or none. */
  addMaterialPictures: (workId: string, title: string, files: readonly File[]) =>
    sendFiles<string>('add_material_pictures', files.map((file) => [file.name, file] as const), { workId, title }),
  addMaterialLink: (workId: string, link: string) => call<string>('add_material_link', { workId, link }),
  keepMaterialAgain: (workId: string, id: string) => call<boolean>('keep_material_again', { workId, id }),
  underlineMaterial: (workId: string, id: string, line: string, on: boolean) => call<void>('underline_material', { workId, id, line, on }),
  materialUsage: (workId: string, id: string) => call<MaterialUse[]>('material_usage', { workId, id }),
  removeMaterial: (workId: string, id: string) => call<void>('remove_material', { workId, id }),
  restoreMaterial: (workId: string, id: string) => call<void>('restore_material', { workId, id }),
  materialPage: (workId: string, id: string, page: number) => call<string>('material_page', { workId, id, page }),
  openMaterialPage: (workId: string, id: string) => call<void>('open_material_page', { workId, id }),
  confirmCanonLine: (workId: string, line: { readonly document: string; readonly line: string; readonly speaker: string | null; readonly addressee: string | null }) =>
    call<CanonDocumentView>('confirm_canon_line', { workId, ...line }),
  dismissCanonProposal: (workId: string, document: string, line: string) =>
    call<CanonDocumentView>('dismiss_canon_proposal', { workId, document, line }),
  attributeCanon: (workId: string, document: string) => call<ReviewStage>('attribute_canon', { workId, document }),
  // Canon documents are in versions like the rest of the work: listed, and put back over what the file holds.
  canonVersions: (workId: string, document: string) => call<VersionList>('canon_versions', { workId, document }),
  /** The exact text a version holds of a canon document: read before it is restored. */
  canonVersionText: (workId: string, document: string, versionId: string) =>
    call<string>('canon_version_text', { workId, document, versionId }),
  restoreCanonVersion: (workId: string, document: string, versionId: string) =>
    call<CanonDocumentView>('restore_canon_version', { workId, document, versionId }),
};
