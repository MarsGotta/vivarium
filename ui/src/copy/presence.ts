// Who is present in a scene: the check the author starts, the proposals she decides and the words around them.
// Re-exported by `es.ts`: every string is still read as `es.presence.<key>`.

export const presenceCopy = {
  presence: {
    checkRelation: 'Comprobar con IA',
    checkPart: 'Comprobar quién está',
    willRead: 'Leerá {scenes} de {parts}.',
    scenesOne: '1 escena',
    scenesMany: '{count} escenas',
    partsOne: '1 parte',
    partsMany: '{count} partes',
    nothingToRead: 'No hay escenas que comprobar ahora.',
    start: 'Comprobar',
    notNow: 'Ahora no',
    stop: 'Detener',
    reading: 'La IA está leyendo las escenas…',
    found: 'La IA ha terminado. Decide qué propuestas aceptas.',
    foundNone: 'La IA no ha encontrado a nadie más.',
    stopped: 'Comprobación detenida. Lo que ya había propuesto sigue aquí.',
    offline: 'Conecta Claude Code o Codex en Ajustes, en Conexiones, para comprobar quién está. Mientras tanto, nada cambia.',
    // In the check panel with no AI connected: the step says in one line what it needs, as «2 · Consistencia» does (S32).
    waiting: '{label} · necesita Claude o Codex conectados.',
    failed: 'La IA no ha podido terminar la comprobación. Puedes volver a intentarlo.',
    busy: 'Hay otra tarea de la IA en marcha. Vuelve a intentarlo cuando termine.',
    proposal: 'Según la IA, {name} está en la escena {number}: “{quote}”',
    partLabel: '{part}, escena {number}',
    card: 'Propuesta de la IA',
    accept: 'Aceptar',
    dismiss: 'Descartar',
    acceptFailed: 'No se ha podido guardar. Si la parte está aprobada, desbloquéala antes de aceptar; si el texto cambió, vuelve a comprobar.',
    dismissFailed: 'No se ha podido descartar. Puedes volver a intentarlo.',
  },
} as const;
