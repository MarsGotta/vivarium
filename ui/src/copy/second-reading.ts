// The independent second reading: before a part is approved and after an AI draft is accepted, another model reads it in a fresh context and leaves comments only. Re-exported by `es.ts`.
export const secondReadingCopy = {
  secondReading: {
    setting: 'Segunda lectura antes de aprobar',
    settingHint: 'Antes de aprobar una parte, y tras aceptar un borrador de la IA, otro modelo la lee de nuevo sin saber cómo se escribió. Solo deja comentarios; el texto sigue siendo tuyo.',
    settingFailed: 'No se ha podido guardar el ajuste. Puedes volver a intentarlo.',
    heading: 'Segunda lectura',
    offer: 'Hacer segunda lectura',
    offerHint: 'Otro modelo la lee con el contexto limpio y solo deja comentarios.',
    running: 'Segunda lectura con {model} en curso…',
    runningHint: 'Otro modelo, con el contexto limpio. Puedes aprobar sin esperarla.',
    approveWithout: 'Aprobar sin esperar',
    ran: 'Segunda lectura hecha con {model}: {found}.',
    foundNone: 'sin comentarios',
    foundOne: '1 comentario',
    foundMany: '{count} comentarios',
    sameModel: 'Con {model} otra vez, en una lectura nueva que no comparte nada con la escritura.',
    skipped: {
      off: 'Sin segunda lectura: está desactivada en Ajustes.',
      noModel: 'Sin segunda lectura: no hay ningún modelo conectado.',
      declined: 'Sin segunda lectura: la dejaste pasar.',
      failed: 'Sin segunda lectura: no pudo terminar.',
    },
    noModel: 'No hay ningún modelo conectado para la segunda lectura.',
    // What «segunda lectura» is, in one clause, where the popover names it with nothing else to say what it is.
    explained: 'Es otra IA que lee la parte antes de aprobarla y solo deja comentarios.',
    failed: 'No se ha podido empezar la segunda lectura.',
    panelRunning: 'Segunda lectura · {model} · en curso',
    panelRan: 'Segunda lectura · {model} · {found}',
  },
} as const;
