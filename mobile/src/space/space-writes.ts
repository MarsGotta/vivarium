// The bridge's handle on her space, watched for what it writes: a write that went through, from whatever screen, is told once, so that
// none of them can be forgotten when the sync is asked. A test reads the bridge's sources and fails on a method that is neither
// one of `WRITES`, one of `QUIET` nor a read it knows.

/** How a write says it went through: it did not throw, or the outcome's tag says so. */
type Took = (result: unknown) => boolean;

const returned: Took = () => true;
const tagged = (tag: string): Took => (result) => (result as { tag?: unknown } | undefined)?.tag === tag;
const done = tagged('Done');

/** The calls that change what travels to the Mac. */
export const WRITES: Readonly<Record<string, Took>> = {
  documentViewAction: done,
  guideViewAction: done,
  createDecision: returned,
  createRoot: returned,
  changeRootProperty: done,
  describeRoot: done,
  renameRoot: done,
  saveRootText: done,
  createRootGroup: returned,
  removeRootProperty: done,
  undoRootRemoval: done,
  createConnectionRoot: done,
  createTemplate: done,
  renameTemplate: done,
  arrangeTemplate: done,
  addTemplateProperty: done,
  changeTemplateProperty: done,
  removeTemplateProperty: done,
  changeTemplateHolds: done,
  deleteTemplate: done,
  changeRootTemplate: done,
  resetTemplate: done,
  copyTemplate: done,
  undoTemplateChange: done,
  addToRoot: returned,
  createAdditionRoot: returned,
  undoAddition: returned,
  changeDiscovery: returned,
  editVoice: returned,
  resolveAlias: returned,
  dropAlias: returned,
  keepAlias: returned,
  createTree: returned,
  setTreeState: returned,
  archiveTree: returned,
  renameTree: returned,
  setSpecies: done,
  addLevel: done,
  removeLevel: done,
  undoLevel: done,
  moveBranch: done,
  markBookPublished: done,
  addBranch: returned,
  outlineChange: returned,
  outlineUndo: returned,
  changeVoice: returned,
  declineVoice: returned,
  bringInCopy: returned,
  saveNamedVersion: (result) => result === 'saved',
  keepUnsavedText: (result) => result === true,
  commentAction: done,
  fixNorm: done,
  addRootAlias: done,
  removeRootAlias: done,
  ignoreName: done,
  ignoreSpelling: done,
  changeSpelling: done,
  publishPart: done,
  unlockPart: done,
  recoverPart: done,
  setMetricsAside: done,
  changeDeliveries: done,
  takeBackArrived: done,
  phoneUnread: returned,
  keepDraft: done,
  takeBack: done,
  copyPart: done,
  writeDownDecision: done,
  markDecision: done,
  editNotebookEntry: done,
  createNote: done,
  createNotePage: returned,
  saveNote: (result) => result !== 'null',
  keepBothNotes: returned,
  removeNote: returned,
  saveTalkAsNote: returned,
  putPartCover: done,
  removePartCover: done,
  restorePartCover: done,
  describePartCover: done,
  saveOutputs: done,
  answerCloudQuestion: returned,
  undoCloudAnswer: returned,
  recoverTree: returned,
  addMaterialFile: returned,
  addMaterialPictures: returned,
  addMaterialRecording: returned,
  addMaterialLink: returned,
  keepMaterialAgain: (result) => result === true,
  removeMaterial: returned,
  restoreMaterial: returned,
  restoreVersion: returned,
};

/** The rest, and why none of them is told: they read, keep what never travels as a file, or are the sync itself. */
export const QUIET: Readonly<Record<string, string>> = {
  savePart: 'the editor tells its own saves, without reading the space again while she types',
  recordVersion: 'puts in a version what her files already say, which was told as it was saved',
  appearance: 'the look of this device',
  rememberRoute: 'which way of looking at Descubrimientos comes up first, on this device',
  rememberViews: 'whether «Vistas» stands open, and what it has said, on this device',
  textSettings: 'the look of this device',
  conversationsBeside: 'the look of this device',
  rebuildIndex: 'a cache',
  libraryOrder: 'how this device lists her trees, kept in a file that does not travel',
  trashTreeOnMac: 'syncs, and is one of `SYNCS`',
  saveBook: 'writes the HTML and the PDF outside her space',
  cancelBook: 'stops a saving under way',
  saveTreeDraft: 'stays on this device until the tree is created',
  discardTreeDraft: 'stays on this device',
  aiEnqueue: 'the queue of requests, sent by its own flush',
  aiDequeue: 'the queue of requests',
  aiFlush: 'syncs, and is one of `SYNCS`',
  aiAsk: 'syncs, and is one of `SYNCS`',
  bringInAsk: 'syncs, and is one of `SYNCS`',
  syncWithMac: 'is the sync, and one of `SYNCS`',
  resolveSyncConflict: 'the sync asks for itself after her choice',
  resolveNoteConflict: 'the sync asks for itself after her choice',
  stillTyping: 'writes nothing',
  takeArrived: 'reads, once, what the syncs brought',
  takeMoved: 'reads, once, where the syncs, the copy and a change of levels took each thing',
  readingChoice: 'the readings this device last marked, in its own settings, which do not travel',
  startOver: 'leaves an empty space, whose first sync is a first copy',
  keepDeviceFilesIn: 'says where this device keeps its own files',
  rememberSearch: 'the last searches stay on this device, outside the space',
  forgetSearches: 'the last searches stay on this device, outside the space',
  startCloud: 'starts the turns with the copy; what they bring is read by the screens of the copy',
  catchUpCloud: 'the turns with the copy, which go on by themselves',
  stopBringing: 'only ends a download between one piece and the next',
  resumeCloudDownload: 'only lets a stopped download go on',
  connectCloud: 'says where the copy is, on this device',
  disconnectCloud: 'forgets where the copy is, on this device',
  bringCloudSpace: 'brings a whole space into an empty one; the screen reads it again as it arrives',
  startGithubSignIn: 'the sign-in of GitHub, kept in the Keychain',
  cancelGithubSignIn: 'the sign-in of GitHub',
  createGithubCopy: 'makes the copy and uploads; changes no file of hers',
};

/** The calls that sync with the Mac, or may sync before what they ask. Any of them, even one that failed halfway, may bring files. */
export const SYNCS: readonly string[] = ['aiFlush', 'aiAsk', 'bringInAsk', 'syncWithMac', 'trashTreeOnMac'];

type Call = (...args: unknown[]) => unknown;

/** The bridge's count of what came from the Mac. */
interface Arrivals {
  arrivals?(): bigint;
}

/** The same handle, telling `wrote` after each call of `WRITES` that went through, with what it was given, and `arrived` after one of
 * `SYNCS` that brought something, or a write that moved files of hers. */
export function watchWrites<T extends object>(space: T & Arrivals, wrote: (given: readonly unknown[]) => void, arrived: () => void = () => undefined): T {
  const calls = new Map<PropertyKey, Call>();
  let seen = space.arrivals?.();
  const look = () => {
    const now = space.arrivals?.();
    if (now === seen) return;
    seen = now;
    arrived();
  };
  return new Proxy(space, {
    get(target, name) {
      const value = Reflect.get(target, name) as unknown;
      if (typeof value !== 'function') return value;
      let call = calls.get(name);
      if (!call) {
        const took = typeof name === 'string' && Object.hasOwn(WRITES, name) ? WRITES[name] : undefined;
        call = (...args: unknown[]) => {
          const result = (value as Call).apply(target, args);
          if (result instanceof Promise && SYNCS.includes(String(name))) return result.finally(look);
          if (!took) return result;
          const tell = (settled: unknown) => {
            if (took(settled)) wrote(args);
            look();
            return settled;
          };
          return result instanceof Promise ? result.then(tell) : tell(result);
        };
        calls.set(name, call);
      }
      return call;
    },
  });
}
