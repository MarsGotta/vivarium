// What the author decided about the plot, and where the version it replaced is still told. Re-exported by `es.ts`.
import { say } from './words';


export const decisionsCopy = {
  decisions: {
    /** The card of Revisar for a sentence that tells what a decision replaced. */
    check: {
      label: 'Una decisión que cambiaste',
      told: 'sigue contando lo que cambiaste en «{name}»{when}.',
      get paragraph() { return say('Párrafo {n} de [=unit:este|esta] {=unit}.'); },
      now: 'Ahora: {decision}',
      open: 'Ver la decisión',
      when: ' el {day}',
    },
    /** The propagation view in the decision's own page. */
    view: {
      heading: 'Dónde sigue contándose lo anterior',
      openFailed: 'No se ha podido abrir ese sitio.',
      help: 'Vivarium busca las frases retiradas en las ramas, las raíces y los documentos de la obra. No cambia ninguna palabra: tú decides cada cambio.',
      one: 'Hay 1 lugar que sigue contando lo anterior.',
      many: 'Hay {count} lugares que siguen contando lo anterior.',
      clear: 'Lo anterior ya no se cuenta en ningún sitio.',
      noPhrases: 'Anota cómo se contaba lo anterior en «Frases retiradas» y Vivarium lo busca en toda la obra.',
      retired: 'Esta decisión está retirada: Vivarium ya no la vigila.',
      published: 'Publicado',
      paragraph: 'Párrafo {n}',
      goTo: 'Ir a la frase',
      propose: 'Proponer los cambios',
      running: '{model} está preparando una propuesta para cada sitio…',
      unavailable: '{agent} no está disponible. Puedes cambiar cada sitio tú misma y Vivarium dejará de avisar.',
      failed: 'No se han podido preparar los cambios. Vuelve a intentarlo.',
      integrity: 'La preparación se ha parado porque algo cambió tus archivos mientras tanto. No se ha escrito nada.',
      nothing: 'No hay ningún cambio propuesto: contarlo pediría inventar algo, o lo que queda está en raíces que no van al equipo. Puedes cambiarlo tú.',
      proposals: 'Cambios propuestos',
      decided: '{accepted} aceptados de {total}',
      stale: 'El texto cambió desde la propuesta. Vuelve a proponer los cambios.',
      decisionFailed: 'No se ha podido guardar tu decisión. Prueba de nuevo.',
      document: { 'zeed.md': 'Semilla', 'tone.md': 'Tono', 'outline.md': 'Escaleta', 'where-we-are.md': 'Dónde estamos' },
      listLabel: 'Lugares que cuentan lo anterior',
    },
  },
} as const;
