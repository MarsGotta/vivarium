// «Preparar para la vista» (P19): the AI proposes the bold names and status marks an old document lacks, and the
// author accepts or sets aside each paragraph. Re-exported by `es.ts`: every string is read as `es.viewMarks.<key>`.

export const viewMarksCopy = {
  viewMarks: {
    prepare: 'Preparar para la vista',
    about: 'La IA propone las negritas y marcas que le faltan al documento. Ves cada cambio y decides si lo aceptas.',
    reading: 'La IA está leyendo el documento…',
    found: 'La IA ha terminado. Decide qué propuestas aceptas.',
    foundNone: 'La IA no ha propuesto ninguna marca.',
    refusedOne: 'Vivarium ha descartado 1 propuesta que cambiaba algo más que las marcas.',
    refusedMany: 'Vivarium ha descartado {count} propuestas que cambiaban algo más que las marcas.',
    stopped: 'Detenido. Lo que ya había propuesto sigue aquí.',
    offline: 'Conecta Claude Code o Codex en Ajustes, en Conexiones, para preparar la vista. Mientras tanto, nada cambia.',
    failed: 'La IA no ha podido terminar. Puedes volver a intentarlo.',
    busy: 'Hay otra tarea de la IA en marcha. Vuelve a intentarlo cuando termine.',
    card: 'Propuesta de la IA para un párrafo',
    now: 'Ahora',
    proposed: 'Con las marcas',
    after: 'Va después de este párrafo',
    added: 'Párrafo nuevo',
    stale: 'El documento ha cambiado desde que la IA lo leyó. Esta propuesta ya no se puede aplicar.',
    accept: 'Aceptar',
    dismiss: 'Descartar',
    acceptFailed: 'No se ha podido guardar. Si el documento cambió, vuelve a prepararlo.',
    dismissFailed: 'No se ha podido descartar. Puedes volver a intentarlo.',
    unreadable: 'No se pueden leer las propuestas que esperaban. Su archivo se queda como está.',
  },
} as const;
