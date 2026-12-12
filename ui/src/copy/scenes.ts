// Scenes inside the parts: the divider, the popover with what the author says about a scene, and the navigator's scene rows.
// Re-exported by `es.ts`: every string is still read as `es.scenes.<key>`.

export const scenesCopy = {
  scenes: {
    scene: 'Escena {n}',
    list: 'Escenas de {label}',
    expand: 'Mostrar las escenas de {label}',
    collapse: 'Ocultar las escenas de {label}',
    rowOpen: 'Ir a la escena {n}',
    newScene: 'Nueva escena',
    newSceneHint: 'Empieza una escena después del párrafo donde está el cursor.',
    noCursor: 'Pon el cursor en un párrafo para empezar una escena.',
    tab: 'Escena {n}. Datos de la escena',
    dialog: 'Escena {n}',
    when: 'Cuándo',
    whenHint: 'En la historia, con tus palabras',
    place: 'Dónde',
    present: 'Quién está',
    presentHint: 'Separa los nombres con comas',
    kind: 'Tipo',
    kindNone: 'Sin tipo',
    note: 'Se guarda en la propia escena, dentro del archivo de la parte.',
    save: 'Guardar',
    join: 'Unir con la anterior',
    joinNote: 'El texto de las dos queda junto. La escena anterior conserva sus datos.',
    close: 'Cerrar',
    failed: 'No se ha podido guardar la escena.',
    outsideChange: 'El archivo cambió fuera de Vivarium. Vuelve a abrir la parte.',
  },
} as const;
