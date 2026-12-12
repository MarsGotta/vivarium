// What the story says about itself: what each character moves, and what it plants and pays.
// Re-exported by `es.ts`: every string is still read as `es.story.<key>`.

export const storyCopy = {
  story: {
    heading: 'Personajes y desenlaces',
    functionTitle: 'Qué mueve cada personaje',
    setupsTitle: 'Lo que se planta y lo que se cumple',
    quiet: '{name} aparece en {count} partes seguidas ({first} a {last}) y no mueve nada.',
    quietFix: 'Dale algo que mover en una próxima parte, o deja que sea de fondo.',
    stalled: 'El arco «{name}» está anunciado y no avanza desde hace {count} partes.',
    stalledSince: 'Avanzó por última vez en {part}.',
    stalledNever: 'Todavía no ha avanzado en ninguna parte.',
    stalledFix: 'Muévelo en la parte que sigue, o ajusta lo que anuncia {place}.',
    paidWithoutSetup: '«{name}» se cumple en {part}, escena {scene}{place}, y nada lo plantó antes.',
    paidWithoutSetupFix: 'Plántalo antes: nómbralo en una escena anterior.',
    plantedNotPaid: '«{name}» se planta en {part}, escena {scene}{place}, y no ha vuelto.',
    plantedNotPaidFix: 'Decide dónde se cumple, o ciérralo o abandónalo en su raíz.',
    atPlace: ' ({place})',
    quote: '«{quote}»',
    openRoot: 'Abrir la raíz',
    openPart: 'Ir a la parte',
    // The strip of a root card.
    strip: 'Función por partes',
    stripCell: '{part}: {what}',
    absent: 'no aparece',
    unseen: 'aparece; aún no has mirado qué mueve',
    quietCell: 'aparece y no mueve nada',
    moved: 'mueve {what}',
    movedArc: 'mueve «{arc}»: {what}',
    arcStrip: 'Avance del arco por partes',
    arcAdvanced: 'avanza',
    arcQuiet: 'no avanza',
    // The Cronología spans.
    spanGap: 'Plantación y desenlace',
    spanPaidWithoutSetup: 'Se cumple en {part}, escena {scene}, y nada lo plantó antes.',
    spanPlantedNotPaid: 'Plantado en {part}, escena {scene}, y no ha vuelto.',
  },
} as const;
