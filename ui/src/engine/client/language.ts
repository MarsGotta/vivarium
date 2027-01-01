// Spelling, the norm, the Mac’s dictionary, reading aloud and dictation.
import { call, listen } from '../call';
import type {
  CommentPlacement,
  DictationEvent,
  DictationModel,
  DictationSettings,
  EditAction,
  IgnoreEdit,
  IgnoredWords,
  ListenSettings,
  LookUpIn,
  NormReport,
  NormSlip,
  PasteOffer,
  SaveReceipt,
  SpeechControl,
  SpeechEvent,
  SpeechVoice,
  SpellingCheck,
  SpellingEdit,
  SpellingParagraph,
  SpellingSettings,
  UnknownNameCard,
  WordEntry,
} from '../bindings';

// Keep Stop, Pause and Speak in order even when their IPC replies are asynchronous.
let speechQueue = Promise.resolve();

function speechControl(control: SpeechControl): Promise<void> {
  const request = speechQueue.then(() => call<void>('speech_control', { control }));
  speechQueue = request.catch(() => undefined);
  return request;
}

export const language = {
  spellingSettings: (edit: SpellingEdit | null = null) => call<SpellingSettings>('spelling_settings', { edit }),
  onSpellingSettingsChanged: (handler: () => void): Promise<() => void> => listen('spelling-settings-changed', () => handler()),
  spellingSuggestions: (word: string) => call<string[]>('spelling_suggestions', { word }),
  ignoreSpelling: (workId: string, edit: IgnoreEdit) => call<IgnoredWords>('ignore_spelling', { workId, edit }),
  // The menu of the text: the Mac's dictionary, and the clipboard where the keyboard is.
  lookUpWord: (word: string) => call<WordEntry | null>('look_up_word', { word }),
  openWord: (word: string, place: LookUpIn) => call<void>('open_word', { word, place }),
  pasteOffer: () => call<PasteOffer>('paste_offer'),
  editText: (action: EditAction) => call<void>('edit_text', { action }),
  unknownNames: (workId: string, branchId: string, flagged: string[]) =>
    call<UnknownNameCard[]>('unknown_names', { workId, branchId, flagged }),
  crutchWords: (next: string[] | null = null) => call<string[]>('crutch_words', { next }),
  checkSpelling: (workId: string | null, paragraphs: SpellingParagraph[]) =>
    call<SpellingCheck>('check_spelling', { workId, paragraphs }),
  listenSettings: (next: ListenSettings | null = null) => call<ListenSettings>('listen_settings', { next }),
  speechVoices: () => call<SpeechVoice[]>('speech_voices'),
  speechControl,
  onSpeech: (handler: (event: SpeechEvent) => void): Promise<() => void> =>
    listen<SpeechEvent>('speech-phase', (event) => handler(event.payload)),
  onDictationSettings: (handler: (settings: DictationSettings) => void): Promise<() => void> =>
    listen<DictationSettings>('dictation-settings', (event) => handler(event.payload)),
  dictationSettings: (next: DictationSettings | null = null) => call<DictationSettings>('dictation_settings', { next }),
  dictationModel: () => call<DictationModel>('dictation_model'),
  dictationDownload: () => call<void>('dictation_download'),
  dictationPause: () => call<void>('dictation_pause'),
  dictationRemove: () => call<void>('dictation_remove'),
  dictationStart: () => call<void>('dictation_start'),
  dictationStop: () => call<void>('dictation_stop'),
  onDictationModel: (handler: (model: DictationModel) => void): Promise<() => void> =>
    listen<DictationModel>('dictation-model', (event) => handler(event.payload)),
  onDictation: (handler: (event: DictationEvent) => void): Promise<() => void> =>
    listen<DictationEvent>('dictation', (event) => handler(event.payload)),
  // The norm check reads the branch as saved; the fix splices only the slips over the bytes it read.
  // With `noted`, the check is written to the decision log: the one the author asks for, not the ones that follow her typing.
  checkNorm: (workId: string, branchId: string, noted: boolean) => call<NormReport>('check_norm', { workId, branchId, noted }),
  // With `only`, some slips of the check as it gave them, the fix is those alone.
  fixNorm: (workId: string, branchId: string, base: string, fix: { placements: CommentPlacement[]; only: readonly NormSlip[] | null }) =>
    call<SaveReceipt>('fix_norm', { workId, branchId, base, placements: fix.placements, only: fix.only }),
};
