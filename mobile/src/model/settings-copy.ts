// The words of Ajustes that only the phone says. Everything the desktop already says (the tasks and their hints, the models, the
// efforts, the themes, the fonts, the dictionary and the norm rules) is read from `@ui/copy/es`.

export const settingsCopy = {
  ai: 'La IA',
  write: 'Escribir',
  appearance: 'Apariencia',
  dictation: 'Dictado',
  /** iOS's own dictation, the keyboard's microphone: information, not a choice. */
  dictationSystem: 'Del sistema',
  spelling: 'Ortografía y norma',
  spellingDetail: 'Diccionario propio, reglas de norma',
  text: 'Letra y tamaño',
  /** «Literata · 18». */
  textMeta: '{font} · {size}',
  back: 'Ajustes',
  /** The last row of Ajustes: the system's share sheet, with the record of errors in one file. */
  shareRecord: 'Compartir el registro de errores',
  /** What the Mac last said is shown while it is away. */
  macAway: 'Tu Mac no responde ahora: esto es lo último que dijo. Lo que cambies esperará aquí hasta que se encuentren.',
  /** Nothing heard from the Mac yet. */
  macNever: 'Tu Mac guarda qué modelo hace cada tarea, porque Claude y Codex trabajan en él. Aparecerá aquí cuando se encuentren.',
  noMac: 'Necesita tu Mac: Claude y Codex trabajan en él.',
  /** A choice of hers that waits: «Pediste Opus · Alto. Esperando a tu Mac». */
  asked: 'Pediste {choice}. {state}',
  /** Her changes to the dictionary or the rules that wait for the Mac; the phone already uses them. */
  spellingWaiting: 'Tus cambios ya cuentan en este dispositivo. {state}',
  spellingFrom: 'Tu diccionario y tus reglas son los de tu Mac: lo que cambies aquí se usa ya y llega a tu Mac cuando se encuentren.',
  spellingUnread: 'No se ha podido leer tu diccionario.',
  model: 'Modelo',
  effort: 'Esfuerzo',
  choose: 'Elegir',
  close: 'Cerrar',
  removeWord: 'Quitar',
  /** The texts the font rows are drawn in. */
  sizeValue: '{size} puntos',
  failed: 'No se ha podido guardar. Puedes volver a intentarlo.',
} as const;
