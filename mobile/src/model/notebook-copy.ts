// The words of the Cuaderno tab and of the pages that hang from Tú, as `design/mobile/` draws them. Words the desktop already has
// (the months, the states of a decision, the findings of Salud) come from the desktop's own copy through its rules.

export const notebook = {
  title: 'Cuaderno',
  where: { eyebrow: 'Dónde estamos · hoy', row: 'Dónde estamos', today: 'hoy' },
  memory: 'Memoria de la obra',
  tracking: 'Seguimiento',
  decisions: 'Decisiones',
  revisions: 'Revisiones',
  deliveries: 'Entregas',
  metrics: 'Métricas',
  back: 'Cuaderno',
  loading: 'Abriendo el Cuaderno…',
  failed: 'No se ha podido leer el Cuaderno.',
  /** The word of «Dónde estamos» when the work has no part she is on. */
  nothingToday: 'Todavía no hay una parte en curso',
  buffer: {
    onTime: 'vas al día, sin colchón',
    ahead: 'con colchón: {parts} por delante',
    behind: 'sin colchón: vas {parts} por detrás',
  },
} as const;

export const decisionsCopy = {
  new: 'Nueva decisión',
  filters: { all: 'Todas', pending: 'Por llevar', decided: 'Decididas' },
  filterLabel: 'Filtrar las decisiones por estado',
  standing: { pending: 'Por llevar al texto', decided: 'Llevada al texto', retired: 'Retirada' },
  contradicts: { one: '{place} lo contradice', many: '{place} lo contradicen' },
  empty: 'Aún no hay decisiones. Apunta una cuando cambies algo de la historia.',
  none: 'Ninguna decisión está en este estado.',
  titleField: 'Qué decidiste',
  create: 'Crear',
  cancel: 'Cancelar',
  createFailed: 'No se ha podido crear la decisión. Vuelve a intentarlo.',
} as const;

export const deliveriesCopy = {
  note: 'Una fecha prevista por parte. Sin recordatorios ni rachas.',
  today: 'hoy',
  toWrite: 'Por escribir',
  draft: 'Borrador',
  noDay: 'Sin día',
  empty: 'Aún no hay entregas previstas.',
} as const;

export const metricsCopy = {
  roots: 'Raíces',
  craft: 'Oficio',
  mentions: 'Menciones por nombre y alias',
  dormant: 'Llevan tiempo sin aparecer',
  noDormant: 'Todas aparecen hace poco.',
  rhythm: 'Ritmo de frases · {part}',
  rhythmLabel: 'Longitud de las frases, párrafo a párrafo',
  flatStretch: 'Tramo plano en los párrafos {first} a {last}.',
  flatStretches: 'Tramos planos',
  flatNone: 'Nada destacable.',
  crutch: 'Tus muletillas',
  crutchNone: 'Aún no has elegido ninguna.',
  parts: 'Una parte tras otra',
  dialogue: 'Diálogo {n} %',
  repeats: 'lo que más repites: {words}',
  empty: 'Aún no hay nada que contar',
  emptyDetail: 'Las métricas cuentan menciones de raíces en las ramas. Aparecen cuando haya ambas.',
} as const;

export const voiceCopy = {
  title: 'Tu voz',
  back: 'Tú',
  edit: 'Editar',
  save: 'Guardar',
  cancel: 'Cancelar',
  tabs: { current: 'Actual', ideal: 'Ideal', distance: 'Distancia' },
  passage: 'Un pasaje que dice «esto es»',
  marked: '{place} · marcado el {day}',
  polish: 'Pulir mi voz',
  polishRow: 'Proponer cambios hacia la voz ideal',
  polishDetail: 'Al cerrar cada ciclo, con pasajes de ejemplo',
  polishNeeds: 'Necesita tu Mac: Claude y Codex trabajan en él.',
  log: 'Registro',
  idealHint: 'Lo que declaras para tu voz ideal',
  declared: 'Lo que declaras',
  traitsField: 'Cómo escribes hoy, un rasgo por línea',
  distanceHint: 'Dónde tu voz de hoy no llega a la ideal',
  emptyCurrent: 'Aún no hay rasgos. Aparecen al cerrar un ciclo, o los escribes tú.',
  emptyIdeal: 'Aún no has dicho cómo quieres sonar. Escríbelo o marca un pasaje.',
  emptyDistance: 'Sin distancia por ahora.',
  blocked: 'Una obra usa ya el nombre de la carpeta de la voz, así que no se puede guardar.',
  failed: 'No se ha podido leer tu voz.',
  saveFailed: 'No se pudo guardar tu voz. Prueba de nuevo.',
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
