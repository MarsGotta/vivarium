/** What the app says while something takes its time, the same words everywhere (EstadosCarga). */
export const waitsCopy = { waits: {
  /** Follows what is being done, once it is long: «Leyendo el documento… · 12 segundos». */
  elapsed: ' · {time}',
  seconds: '{n} segundos',
  minute: '1 minuto',
  minutes: '{n} minutos',
  stuckTitle: 'Tarda más de lo normal',
  stuckReading: 'No contesta desde hace {time}. Lo que escribiste sigue aquí.',
  stuckAgent: '{agent} no contesta desde hace {time}. Lo que escribiste sigue aquí.',
  goOn: 'Seguir esperando',
  stop: 'Parar',
  stopped: 'Has parado la espera.',
  retry: 'Volver a intentarlo',
  working: 'Trabajando',
  openingWork: 'Abriendo «{title}»…',
  openingPart: 'Abriendo el texto…',
  openingRoot: 'Abriendo la raíz…',
  saving: 'Guardando…',
  copied: 'Copiado',
  /** What a screen reader says of a page whose shape is drawn while it opens. */
  opening: 'Abriendo',
  /** The phone and the tablet: who is asked is Claude, Codex or the Mac. */
  stuckDetail: '{who} no contesta desde hace 30 segundos. Lo que escribiste sigue aquí.',
  mac: 'Tu Mac',
  /** The system's own app, which hands over the files while they are copied. */
  files: 'Archivos',
  askingMac: 'Preguntando a tu Mac…',
  /** When what failed gives no reason of its own. */
  failed: 'No se ha podido hacer.',
} } as const;
