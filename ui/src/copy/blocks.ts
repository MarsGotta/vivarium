// The handle of a block, its «+» and its menu. Re-exported by `es.ts`: every string is read as `es.blocks.<key>`.

export const blocksCopy = {
  blocks: {
    add: 'Insertar un bloque debajo',
    grip: 'Arrastra para mover el bloque. Púlsalo para ver sus acciones.',
    menuLabel: 'Acciones del bloque',
    moveUp: 'Mover arriba',
    moveDown: 'Mover abajo',
    duplicate: 'Duplicar',
    remove: 'Eliminar',
    turnInto: 'Convertir en',
    toTitle: 'Título',
    toList: 'Lista',
    toQuote: 'Cita',
    // Said on the entries that do not apply to a block the editor shows as it is and never rewrites.
    fixed: 'Este bloque se conserva tal cual: se puede mover, pero no copiar ni eliminar.',
    // Said where the handle would be, while the text is protected.
    protectedLine: 'El texto está protegido: desbloquéalo para mover o cambiar bloques.',
    selected: 'Bloque seleccionado',
    // Said after a block is dragged from the editor onto another part or document of the navigator.
    movedOne: 'Bloque movido a «{name}»',
    movedMany: 'Bloques movidos a «{name}»',
    moveUndone: 'Bloques de vuelta en su sitio',
    moveLocked: 'El texto de «{name}» está protegido: desbloquéalo para mover bloques ahí. No se ha movido nada.',
    moveStale: 'Un archivo cambió fuera de Vivarium. No se ha movido nada.',
    moveFailed: 'No se ha podido mover el bloque. No ha cambiado ningún archivo.',
    undo: 'Deshacer',
  },
} as const;
