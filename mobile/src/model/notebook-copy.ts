// The words of the Cuaderno tab and of the pages that hang from Tú, as `design/mobile/` draws them. Words the desktop already has
// (the months, the states of a decision, the findings of Salud) come from the desktop's own copy through its rules.

export const notebook = {
  title: 'Cuaderno',
  memory: 'Memoria de la obra',
  tracking: 'Seguimiento',
  decisions: 'Decisiones',
  revisions: 'Revisiones',
  notes: 'Notas',
  deliveries: 'Entregas',
  metrics: 'Métricas',
  back: 'Cuaderno',
  loading: 'Abriendo el Cuaderno…',
  failed: 'No se ha podido leer el Cuaderno.',
} as const;

export const decisionsCopy = {
  new: 'Nueva decisión',
  filters: { all: 'Todas', pending: 'Por llevar', retired: 'Retiradas' },
  contradicts: { one: '{place} lo contradice', many: '{place} lo contradicen' },
} as const;

export const notesCopy = {
  new: 'Nueva nota',
  /** A conversation is kept as a note from the Mac, where its menu is. */
  empty: 'Aún no hay notas. Escribe una, o guarda una conversación del chat desde tu Mac.',
} as const;

export const voiceCopy = {
  title: 'Tu voz',
  back: 'Tú',
  tabs: { current: 'Actual', ideal: 'Ideal', distance: 'Distancia' },
  polish: 'Pulir mi voz',
  polishNeeds: 'Necesita tu Mac: Claude y Codex trabajan en él.',
  blocked: 'Una obra usa ya el nombre de la carpeta de la voz, así que no se puede guardar.',
  failed: 'No se ha podido leer tu voz.',
} as const;

export const healthCopy = {
  title: 'Salud',
  one: 'Salud · 1 aviso',
  many: 'Salud · {n} avisos',
  rowOne: '1 aviso',
  rowMany: '{n} avisos',
  note: 'Solo aparece cuando algo pide arreglo. No mira redes/ ni marca/.',
  nothing: 'Nada pide arreglo.',
  close: 'Cerrar',
  choose: 'Elegir de quién es',
  failed: 'No se ha podido leer la salud del proyecto.',
} as const;
