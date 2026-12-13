// The scenes against the story's time and against who knows what: the warnings of Comprobar, the scene
// lanes of Cronología and the names the scene popover suggests. Re-exported by `es.ts`: every string is
// still read as `es.storyChecks.<key>`.

export const storyChecksCopy = {
  storyChecks: {
    heading: 'Cronología y quién sabe',
    group: 'Avisos de las escenas',
    timeBadge: 'Cronología',
    ledgerBadge: 'Quién sabe',
    place: '{part} · escena {n}',
    placeWith: '{part} · escena {n} · {place}',
    goTo: 'Ir a la escena',
    fixLabel: 'Qué hacer',
    unknownWhen: 'sin fecha',
    outOfOrder: 'Se cuenta después de la escena {other} ({otherWhen}) y ocurre antes ({when}), y no dice que sea un recuerdo.',
    outOfOrderFix: 'Corrige la fecha, mueve la escena o ponle el tipo «Recuerdo».',
    cueContradicts: 'Abre con «{cue}», pero su fecha ({when}) no es posterior a la de la escena {other} ({otherWhen}).',
    cueContradictsFix: 'Corrige la fecha o cambia cómo abre la escena.',
    outsideSpan: 'Ocurre fuera de los {days} días que cubre su episodio{range}.',
    outsideSpanRange: ' (del {from} al {to})',
    outsideSpanFix: 'Corrige su fecha, o los días que cubre el episodio en el índice de la obra.',
    restrictedAlias: '{speaker} dice «{word}», un apodo de {root} que no es suyo.',
    restrictedAliasFix: 'Cambia el apodo en esta línea, o añade a {speaker} a quienes lo usan en la ficha de {root}.',
    unknownFact: '{speaker} habla de «{word}» antes de la escena donde lo sabe ({where}).',
    unknownFactFix: 'Mueve o cambia la línea, o corrige desde dónde lo sabe {speaker} en la ficha de {root}.',
    unknownFactNever: '{speaker} habla de «{word}», pero en la ficha de {root} figura que no lo sabe.',
    unknownFactNeverFix: 'Cambia la línea, o quita a {speaker} de quienes no lo saben.',
    failed: 'No se han podido leer los avisos de las escenas.',
    timeline: {
      scenes: 'Escenas',
      scenesHint: 'Dentro de cada parte, con cuándo y dónde ocurren',
      scenesNone: 'Aún no hay escenas con cuándo o dónde. Se ponen desde la ventana de cada escena.',
      noWhen: 'Sin cuándo',
      scene: 'Escena {n} de {part}',
      sceneLabel: 'Escena {n} de {part}: {when}',
      warned: 'Tiene un aviso en Comprobar',
      unplaced: 'No se puede leer como un momento de la historia',
      legendWarned: 'Escena con aviso',
      legendScene: 'Escena',
    },
    suggest: {
      place: 'Lugares que nombra',
      present: 'Quién aparece',
      use: 'Usar {name}',
      add: 'Añadir {name}',
    },
  },
} as const;
