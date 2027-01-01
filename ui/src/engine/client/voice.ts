// The author’s voice, their preferences and the style of the work.
import { call, emit, listen } from '../call';
import type {
  PreferenceEdit,
  PreferencesView,
  StyleCapsView,
  StyleReport,
  VoiceAction,
  VoiceSentence,
  VoiceSkillReceipt,
  VoiceVersion,
  VoiceView,
} from '../bindings';

export const voice = {
  styleCaps: () => call<StyleCapsView>('style_caps'),
  editStyleCaps: (workId: string | null, text: string) => call<StyleCapsView>('edit_style_caps', { workId, text }),
  styleReport: (workId: string, branchId: string) => call<StyleReport>('style_report', { workId, branchId }),
  preferences: () => call<PreferencesView>('preferences'),
  addPreference: (edit: PreferenceEdit) => call<PreferencesView>('add_preference', { edit }),
  editPreference: (id: string, edit: PreferenceEdit) => call<PreferencesView>('edit_preference', { id, edit }),
  removePreference: (id: string) => call<PreferencesView>('remove_preference', { id }),
  decidePreference: (id: string, accept: boolean, scene: string | null) =>
    call<PreferencesView>('decide_preference', { id, accept, scene }),
  /** The author's voice, shared across their works. */
  voice: () => call<VoiceView>('voice'),
  /** Turns "Polish my voice" on or off. */
  setVoicePolish: (polish: boolean) => call<boolean>('set_voice_polish', { polish }),
  /** Asks where to save the voice as a skill and writes it there; null when the author closes the panel. */
  exportVoiceSkill: () => call<VoiceSkillReceipt | null>('export_voice_skill'),
  /** Marks a passage of a branch as "this is it" for the ideal voice. */
  markVoice: (workId: string, branchId: string, quote: string) => call<void>('mark_voice', { workId, branchId, quote }),
  /** Makes one change to the voice of a kind of writing and reads the voice again. */
  changeVoice: (kind: string, action: VoiceAction) => call<VoiceView>('change_voice', { kind, action }),
  /** Puts back what the last change to the voice wrote. */
  undoVoice: () => call<VoiceView>('undo_voice'),
  voiceHistory: (kind: string, name: string) => call<VoiceVersion[]>('voice_history', { kind, name }),
  voiceSentences: (query: string) => call<VoiceSentence[]>('voice_sentences', { query }),
  declineVoice: (text: string) => call<void>('decline_voice', { text }),
  /** Starts an empty voice from a document the author chooses; false when they choose none. */
  bringVoice: (kind: string) => call<boolean>('bring_voice', { kind }),
  /** The window of Ajustes asks the main one for Tu voz. */
  openVoicePage: () => emit('open-voice'),
  onOpenVoicePage: (handler: () => void): Promise<() => void> => listen('open-voice', () => handler()),
};
