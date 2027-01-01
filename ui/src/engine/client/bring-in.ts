// Bringing in a folder the author already has.
import { call, listen } from '../call';
import type {
  BibleKind,
  ConflictChoice,
  ConflictTexts,
  FileDecision,
  GroupDecision,
  GroupKind,
  Migration,
  MigrationOffer,
  MigrationProblem,
  ReviewStage,
  SpacePlan,
} from '../bindings';

export const bringIn = {
  migrationOffers: () => call<MigrationOffer[]>('migration_offers'),
  migration: (folder: string) => call<Migration>('migration', { folder }),
  /** Asks the AI for the proposal and waits for the run to end. */
  runMigrationProposal: (folder: string) => call<ReviewStage>('run_migration_proposal', { folder }),
  decideMigrationGroup: (folder: string, kind: GroupKind, decision: GroupDecision) =>
    call<void>('decide_migration_group', { folder, kind, decision }),
  decideMigrationFile: (folder: string, path: string, decision: FileDecision | null) =>
    call<void>('decide_migration_file', { folder, path, decision }),
  decideMigrationConflict: (folder: string, path: string, choice: ConflictChoice | null) =>
    call<void>('decide_migration_conflict', { folder, path, choice }),
  setMigrationKind: (folder: string, id: string, kind: BibleKind) => call<void>('set_migration_kind', { folder, id, kind }),
  setMigrationPublished: (folder: string, id: string, day: string | null) =>
    call<void>('set_migration_published', { folder, id, day }),
  setMigrationTitle: (folder: string, title: string) => call<void>('set_migration_title', { folder, title }),
  migrationConflictTexts: (folder: string, path: string) => call<ConflictTexts>('migration_conflict_texts', { folder, path }),
  correctMigrationItem: (folder: string, id: string, name: string, label: string | null) =>
    call<void>('correct_migration_item', { folder, id, name, label }),
  applyMigration: (folder: string) => call<MigrationProblem | null>('apply_migration', { folder }),
  undoMigration: (folder: string) => call<string[]>('undo_migration', { folder }),
  /** What the whole space holds that can be brought in, and what the author is asked before it is. */
  spacePlan: () => call<SpacePlan>('space_plan'),
  setSpaceName: (name: string) => call<void>('set_space_name', { name }),
  setWorkKit: (source: string, kit: string | null) => call<void>('set_work_kit', { source, kit }),
  setWorkTitle: (source: string, title: string) => call<void>('set_work_title', { source, title }),
  setWorkIncluded: (source: string, included: boolean | null) => call<void>('set_work_included', { source, included }),
  decideDuplicate: (first: string, second: string, decision: string | null) =>
    call<void>('decide_duplicate', { first, second, decision }),
  /** Applies the plan of the space: its name and the works made of texts. */
  bringInSpace: () => call<MigrationProblem | null>('bring_in_space'),
  /** Calls `handler` each time the conversion of a folder made progress, ended or was undone. */
  onMigrationChanged: (handler: (folder: string) => void): Promise<() => void> =>
    listen<string>('migration-changed', (event) => handler(event.payload)),
};
