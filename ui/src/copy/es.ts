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
  titleBar: {
    separator: '/',
    crumbSeparator: ' · ',
  },
  cycle: {
    toolbar: 'Ciclo {of}',
    of: { masculine: 'del', feminine: 'de la' } satisfies ByGender,
    more: 'Más acciones del ciclo',
    copy: 'Copiar el texto para publicar',
    shortcut: '⇧⌘C',
    copied: { masculine: 'copiado', feminine: 'copiada' } satisfies ByGender,
    success: '{label} {copied} · unos {minutes} min de lectura',
    unrecorded: '{label} {copied}, pero no se ha podido anotar en el registro',
    outside: 'No se ha copiado: {article} {noun} ha cambiado fuera de Vivarium',
    failed: 'No se ha podido copiar el texto',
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
    commentsTab: 'Comentarios',
    chatTitle: 'El chat necesita una IA',
    chatBody: 'Conecta Claude o Codex para idear, revisar y pedir borradores. Todo lo demás funciona igual.',
  },
  comments: {
    selection: 'Acciones sobre la selección',
    comment: 'Comentar',
    own: 'Comentario tuyo',
    personal: 'Solo para mí',
    cancel: 'Cancelar',
    accept: 'Aceptar',
    reject: 'Rechazar',
    rejectTitle: 'Rechazar la propuesta',
    reason: 'Motivo',
    errorReason: 'Es un error',
    styleReason: 'Es mi estilo',
    noReason: 'Sin motivo',
    accepted: 'Aceptado',
    rejected: 'Rechazado',
    open: 'Abiertos',
    resolved: 'Resueltos',
    state: 'Estado',
    all: 'Todas',
    filter: 'Filtrar por etiqueta',
    labels: { norma: 'Norma', oficio: 'Oficio', voz: 'Voz', continuidad: 'Continuidad', gusto: 'Gusto' },
    openOne: '1 abierto',
    openMany: '{count} abiertos',
    detachedOne: '1 comentario suelto: su fragmento ya no está',
    detachedMany: '{count} comentarios sueltos: sus fragmentos ya no están',
    detachedHeading: 'Sueltos · su fragmento ya no está',
    cited: 'Citaba',
    empty: 'Sin comentarios',
    unavailable: 'No se pudieron leer los comentarios.',
    stale: 'El fragmento ha cambiado',
    staleNote: 'El fragmento ha cambiado. Selecciónalo de nuevo para comentar.',
    failed: 'No se pudo guardar el comentario.',
    pending: 'La decisión está pendiente de guardar.',
  },
  versions: {
    tab: 'Versiones',
    title: 'Versiones de esta rama',
    hint: 'Automáticas al hacer una pausa larga, al aceptar una propuesta y al cerrar un ciclo.',
    // The kit names the kind of branch: «Versiones de la parte», «Versiones del capítulo».
    listLabel: { masculine: 'Versiones del {noun}', feminine: 'Versiones de la {noun}' } satisfies ByGender,
    now: 'Ahora',
    named: 'con nombre',
    automatic: 'Automática',
    readOnly: 'solo lectura',
    back: 'Volver a ahora',
    restore: 'Recuperar esta versión',
    note: 'Recuperar no borra nada: crea una versión nueva con este texto.',
    // The states the canvas does not draw. Proposed with the versions change; the person may rewrite them.
    unreadableList: 'No se pudieron leer las versiones.',
    unreadable: 'No se pudo leer esta versión.',
    notRestored: 'No se pudo recuperar esta versión.',
    // The months as the list writes them: «4 dic», «14 nov».
    shortMonths: ['ene', 'feb', 'mar', 'abr', 'may', 'jun', 'jul', 'ago', 'sep', 'oct', 'nov', 'dic'],
  },
  statusBar: {
    saved: 'Guardado',
    // The copy the canvas does not draw, decided by the orchestrator under the product owner's delegation.
    unsaved: 'Sin guardar',
    noAi: 'Sin IA conectada',
  },
  norm: {
    check: 'Comprobar',
    heading: 'Comprobar antes de publicar',
    step: 'Sin IA',
    done: 'hecho',
    clean: 'Sin avisos de norma',
    stale: 'La parte ha cambiado desde la comprobación. Vuelve a comprobarla.',
    aviso: 'aviso',
    avisos: 'avisos',
    deNorma: 'de norma',
    raya: 'raya',
    rayas: 'rayas',
    comillas: 'comillas',
    dots: 'puntos suspensivos',
    space: 'espacio doble',
    fix: 'Arreglar los {n}',
    close: 'Cerrar',
    nothingBlocks: 'Nada bloquea: tú decides cuándo está lista.',
    count: 'Norma {n}',
    markInPanel: 'Marcar como publicada…',
    mark: 'Marcar como publicada',
  },
  resume: {
    heading: 'Dónde estamos',
    // The drawing puts a middle dot before the line that says when the section was written or edited.
    closed: '· escrito al cerrar el ciclo, {day}',
    edited: '· editado {day}',
    follow: 'Seguir en {article} {label}',
    last: 'Lo último que escribiste, {when}',
    article: { masculine: 'el', feminine: 'la' } satisfies ByGender,
  },
  when: {
    today: 'hoy',
    yesterday: 'ayer',
    daysAgo: 'hace {days} días',
    date: 'el {day} de {month}',
    dateOfYear: 'el {day} de {month} de {year}',
    weekday: 'el {weekday}',
    atMany: '{day} a las {time}',
    atOne: '{day} a la {time}',
    // Indexed as Date.getDay() does: Sunday first.
    weekdays: ['domingo', 'lunes', 'martes', 'miércoles', 'jueves', 'viernes', 'sábado'],
    months: ['enero', 'febrero', 'marzo', 'abril', 'mayo', 'junio', 'julio', 'agosto', 'septiembre', 'octubre', 'noviembre', 'diciembre'],
  },
  outside: {
    // The drawn sentence also says that both versions are kept; keeping the outside one as a version waits for a scenario of its own.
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
  publish: {
    title: '¿Marcar {article} {label} como {published}?',
    body: 'Vivarium no publica por ti. Hazlo en Wattpad y vuelve aquí para marcarla.',
    marking: 'Al marcarla',
    reading: 'Unos {minutes} minutos de lectura',
    oneMinute: 'Un minuto de lectura',
    comments: 'Quedan {count} comentarios abiertos. No bloquean nada.',
    oneComment: 'Queda 1 comentario abierto. No bloquea nada.',
    cancel: 'Cancelar',
    confirm: 'Marcar como publicada',
    failed: 'No se ha podido guardar {article} {label}. No se ha marcado como {published}.',
    outside: '{Article} {label} ha cambiado fuera de Vivarium. No se ha marcado como {published}.',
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
