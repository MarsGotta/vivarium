// The words of «Nuevo árbol» (P3) that the boards draw and the desktop has not: the question of the kind, the card that says how the
// tree would start, the iPad's «Lo que va saliendo» and the pill to write in. Everything else is the desktop's (`es.newTree`).

export const newTreeWords = {
  /** What the button is doing while the tree is made, for a screen reader. */
  creating: 'Creando el árbol',
  /** `.vm-msg`: the question above the kinds. */
  kindAsk: '¿Qué especie es? Decide cómo se nombra la obra, qué te propongo y qué sale al publicar.',
  /** A free work is asked how it divides and how it comes out, as turns of the same conversation (NuevoArbolLibre). */
  divideAsk: '¿Cómo la vas a dividir?',
  releaseAsk: '¿Sale todo junto o por entregas?',
  /** `.vm-input`. */
  placeholder: 'Escribe o dicta…',
  dictate: 'Dictar',
  /** `.vm-card h3`: «Así empezaría «Las noches largas»». */
  startsAs: (name: string) => `Así empezaría «${name}»`,
  keepTalking: 'Seguir hablando',
  /** The iPad's column, `.vm-sec`. */
  side: 'Lo que va saliendo',
  provisional: 'Título provisional',
  kind: 'Especie',
  zeed: 'Semilla',
  outline: 'Escaleta',
  /** «2 raíces». */
  roots: (count: number) => (count === 1 ? '1 raíz' : `${count} raíces`),
  /** The sheet where the Semilla is edited and the roots are decided. */
  sheetClose: 'Cerrar',
  /** The name a tree has before she gives it one, where the card says how it would start. */
  unnamed: 'Sin nombre',
} as const;
