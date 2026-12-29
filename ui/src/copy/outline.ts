// The Escaleta's view of the work: the tree in reading order, below the outline's own text.
export const outlineCopy = {
  outline: {
    heading: 'La obra, rama a rama',
    intro: 'Las ramas de tu obra, en el orden en que se leen. Elige una para abrirla.',
    label: 'La obra, rama a rama',
    loading: 'Leyendo la obra…',
    loadFailed: 'No se ha podido leer la obra',
    retry: 'Reintentar',
    emptyHeading: 'Aún no hay ramas',
    emptyBody: 'Cuando añadas ramas, aparecerán aquí en el orden en que se leen, con su estado y su punto de vista. Se añaden con «+» junto a «Ramas», en el navegador.',
    collapse: 'Plegar {label}',
    expand: 'Desplegar {label}',
    rows: 'Ramas de {label}',
    rowsLoose: 'Ramas sueltas',
    resume: 'Sigues en',
    pointOfView: 'Punto de vista: {name}',
    words: '{words} palabras',
    linkTip: '⌘ clic para abrir {label}',
    openLink: 'Abrir {label}',
    day: '{weekday} {day} {month}',
    dayJoin: '{status} · {day}',
  },
} as const;
