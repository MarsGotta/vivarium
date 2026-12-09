// The Spanish copy of the interface. Every user-facing string lives here, none inline in a component.
// Kit words (episodio, capítulo, parte…) never appear: they come from the kit's data with each level.
import type { Gender } from '../engine/bindings';

export interface ByGender {
  readonly masculine: string;
  readonly feminine: string;
}

export const es = {
  window: {
    controls: 'Controles de la ventana',
  },
  library: {
    heading: 'Biblioteca',
    eyebrow: 'Espacio de autoría',
    trees: 'Tus árboles',
    treesLabel: 'Árboles de este espacio',
  },
  notASpace: {
    // The copy the canvas does not draw, decided by the orchestrator under the product owner's delegation.
    message: 'Esta carpeta no es un espacio de Vivarium.',
  },
  // The first-start sheet of EstadosBiblioteca.dc.html, with the one action that works today.
  firstStart: {
    title: '¿Dónde guardas tus árboles?',
    body: 'Vivarium trabaja sobre una carpeta tuya, en Markdown. Si dejas de usarlo, todo sigue ahí.',
    choose: 'Elegir una carpeta existente',
    // The prompt of the Mac's own folder chooser: copy the canvas does not draw.
    prompt: 'Elige la carpeta donde guardas tus árboles',
  },
  titleBar: {
    separator: '/',
    crumbSeparator: ' · ',
  },
  navigator: {
    label: 'Navegador del árbol',
    tabsLabel: 'Ramas y raíces',
    tab: 'Ramas',
    treeLabel: 'Ramas',
    help: 'Qué es una rama',
    helpTip: 'Rama (Branch) · Un trozo de texto que puede contener otros: {levels}.',
    add: 'Añadir rama',
    addTip: 'Añadir {levels}',
    addMenu: 'Añadir una rama',
    near: 'Junto a «{label}»',
    expand: 'Desplegar {label}',
    collapse: 'Plegar {label}',
  },
  newBranch: {
    new: { masculine: 'Nuevo', feminine: 'Nueva' } satisfies ByGender,
    article: { masculine: 'el', feminine: 'la' } satisfies ByGender,
    pattern: '{new} {noun} en {article} {parentNoun} {parentNumber}',
    top: '{new} {noun}',
  },
  status: {
    published: { masculine: 'publicado', feminine: 'publicada' } satisfies ByGender,
    draft: 'borrador',
    empty: { masculine: 'vacío', feminine: 'vacía' } satisfies ByGender,
  },
  badge: {
    published: { masculine: 'Publicado', feminine: 'Publicada' } satisfies ByGender,
    draft: 'Borrador',
  },
  editor: {
    label: 'Texto de la rama',
    placeholder: 'Empieza a escribir…',
  },
  panel: {
    label: 'Panel',
    tabsLabel: 'Panel del árbol',
    chatTab: 'Chat',
    chatTitle: 'El chat necesita una IA',
    chatBody: 'Conecta Claude o Codex para idear, revisar y pedir borradores. Todo lo demás funciona igual.',
  },
  statusBar: {
    saved: 'Guardado',
    // The copy the canvas does not draw, decided by the orchestrator under the product owner's delegation.
    unsaved: 'Sin guardar',
    noAi: 'Sin IA conectada',
  },
  outside: {
    // The drawn sentence also says that both versions are kept; no version is kept until the versions change.
    title: '{Article} {label} cambió fuera de Vivarium',
    article: { masculine: 'El', feminine: 'La' } satisfies ByGender,
    edited: { masculine: 'lo', feminine: 'la' } satisfies ByGender,
    body: 'Otro programa {it} editó {at}. Elige con cuál sigues.',
    atMany: 'a las {time}',
    atOne: 'a la {time}',
    followOutside: { masculine: 'Seguir con el de fuera', feminine: 'Seguir con la de fuera' } satisfies ByGender,
    keepMine: { masculine: 'Mantener el mío', feminine: 'Mantener la mía' } satisfies ByGender,
    diff: 'Ver diferencias',
    hideDiff: 'Ocultar diferencias',
    outsideColumn: 'Fuera de Vivarium',
    mineColumn: { masculine: 'El tuyo', feminine: 'La tuya' } satisfies ByGender,
    noDifferences: 'No se ve ninguna diferencia en el texto.',
    unreadable: 'No se pudo leer la versión de fuera.',
  },
} as const;

/** Replaces each `{name}` of a copy string with its value. */
export function fill(template: string, values: Readonly<Record<string, string>>): string {
  return template.replace(/\{(\w+)\}/g, (whole, name: string) => values[name] ?? whole);
}

/** The form of a gendered phrase that agrees with the kit's gender for a level. */
export function agree(forms: ByGender, gender: Gender): string {
  return forms[gender];
}
