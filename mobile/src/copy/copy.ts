// The words of the boards of this wave, in the app's Spanish. The «hub» wording follows the owner's decision of
// 2026-12-20 («Wording for the hub»): the Mac is where Claude and Codex work, and the works live on the phone and the Mac. What a work
// calls its own things is said with `say`, in a getter: the words are the open work's each time it is read.

import { es } from '@ui/copy/es';
import { addToRoot } from '@ui/copy/add-to-root';
import { datesCopy } from '@ui/copy/dates';
import { either, say } from '@ui/copy/words';

export type Device = 'iPhone' | 'iPad';

export const tabs = {
  label: 'Secciones',
  ramas: 'Ramas',
  raices: 'Raíces',
  cuaderno: 'Cuaderno',
  tu: 'Tú',
} as const;

/** The motto and «Cómo hablamos aquí» are the Mac's own words; the phone only adds an icon to each term. */
const TERM_ICONS = ['trees', 'sprout', 'git-branch', 'network', 'shapes'] as const;

export const welcome = {
  tagline: es.welcome.motto,
  vocabularyTitle: es.welcome.vocabulary,
  vocabulary: es.welcome.terms.map(({ term, meaning }, at) => ({ icon: TERM_ICONS[at] ?? 'sprout', term, text: meaning })),
  aiTitle: 'La IA, si la quieres',
  mac: { name: 'Tu Mac', detail: 'Claude y Codex trabajan en él', connect: 'Conectar' },
  dictation: { name: 'Dictado', detail: 'El del sistema, sin conexión', ready: 'Listo' },
  aiFootIPad: 'Claude y Codex trabajan en tu Mac. Sin IA, el editor, las raíces, los mapas y la ortografía funcionan igual.',
  livesIPhone: 'Tus obras viven en este iPhone y en tu Mac. Nada sale de ellos sin que lo pidas.',
  livesIPad: 'Tus obras viven en este iPad y en tu Mac. Nada sale de ellos sin que lo pidas.',
  start: 'Empezar',
  withoutAi: 'Seguir sin IA',
} as const;

export const library = {
  title: es.library.heading,
  newTree: { name: es.library.newTree },
  noTrees: { title: es.library.empty, line: 'Empieza uno conversando.' },
  /** Her space is there and could not be read: it is not the same as having no trees. */
  unread: 'No se ha podido leer tu espacio. Tus archivos siguen aquí: cierra Vivarium y vuelve a abrirlo.',
  /** From another screen that has nothing to show without one. */
  go: 'Ir a la biblioteca',
  /** The «…» of a tree and the heading of its states (`iPhoneBiblioteca`, `iPhoneBibliotecaEstado`). */
  treeActions: 'Estado y más acciones',
  stateHeading: 'En qué punto está',
  /** Why the Mac did not take a tree to its Trash. */
  away: 'Ahora no hay conexión con tu Mac.',
  otherSpace: 'Tu Mac tiene abierto otro espacio.',
} as const;

export const you = {
  title: 'Tú',
  writing: 'Tu escritura',
  writingNow: 'Escribiendo «{title}»',
  voice: 'Tu voz',
  guide: 'Guía de práctica',
  app: 'Vivarium',
  health: 'Salud',
  settings: 'Ajustes',
  lives: 'Todo vive en este iPhone, en Archivos › Vivarium.',
} as const;

export const branches = {
  edit: 'Editar',
  done: 'OK',
  following: 'Sigues con',
  toWrite: 'por escribir',
  none: 'Aquí aparecerá lo que escribas en esta obra.',
} as const;

/** The four pages that are always at hand: over the tabs of the iPad's sidebar, and first in the iPhone's Ramas. */
export const treePages = {
  title: 'Árbol',
  today: 'hoy',
  /** Over the question of the Semilla on the iPhone, which has no room to say of what. */
  question: 'La pregunta',
} as const;

/** What the sheet or the panel says of what was touched in a visual view. */
export const touched = {
  title: 'Detalle',
  open: 'Abrir',
  close: 'Cerrar',
  back: 'Atrás',
} as const;

/** The iPhone's notice of what changed outside: its title in one line, as `iPhoneCambiosFuera` draws it. */
export const arrived = {
  many: '{count} archivos han cambiado fuera',
} as const;

/** The two views of the whole work, always in the iPad's bar. */
export const places = {
  map: 'Mapa',
  metrics: 'Métricas',
} as const;

export const sidebar = {
  mode: es.navigator.modesLabel,
  hide: 'Ocultar lateral',
  show: 'Mostrar lateral',
  menu: 'Menú del autor',
} as const;

/** «3 árboles». */
export function treesCount(count: number): string {
  return count === 1 ? '1 árbol' : `${count} árboles`;
}

/** The name of the conversation and its ⋯, as iPhoneGuardarNota draws them. */
export const talks = {
  others: 'Otras conversaciones',
} as const;

export const write = {
  back: 'Ramas',
  chat: 'Chat y comentarios',
  more: 'Más',
  get missing() { return say('No se pudo abrir [=unit:este|esta] {=unit}.'); },
  /** A part that is not in its folder and could not be put back, while what she wrote is on the screen. */
  notBack: 'No se ha podido recuperar. Lo escrito sigue aquí.',
  /** `.vm-prep`: the line that prepares the part, folded. */
  prepare: { fold: 'Plegar Preparar', unfold: 'Desplegar Preparar' },
  tools: {
    insert: 'Insertar',
    comment: 'Comentar',
    dictate: 'Dictar',
    ai: 'IA',
    review: 'Revisar',
  },
  toolbar: 'Herramientas de escritura',
  /** The iPad's bar, `.vt-bar`: the actions of the part. */
  bar: { review: 'Revisar', draft: 'Borrador', panel: 'Panel' },
} as const;

/** What she wrote in a part and no file has yet, said on every other screen. */
export const waiting = {
  region: 'Texto sin guardar',
  title: 'Hay texto sin guardar',
  body: 'Sigue en este dispositivo. Ábrelo para guardarlo.',
  /** When nothing of what waits has a page to open. */
  kept: 'Sigue en este dispositivo.',
  /** Beside the name of a root that is no longer there, whose text is read in the notice. */
  gone: 'su raíz ya no se abre',
  /** The same for a text of her voice that no longer has a field, as of a trait another device renamed or removed. */
  goneField: 'ya no está en Tu voz',
  copy: 'Copiar el texto',
  copied: 'Copiado',
  discard: 'Descartar',
  discardAsk: '¿Descartar este texto? No se puede recuperar.',
} as const;

/** The review of a part: the sheet that closes, the segments of the comments, Comprobar and Mencionar, in the words of the boards. */
export const review = {
  /** A note's question that could not be answered: the two texts are as they were. */
  choiceFailed: 'No se ha podido. Lo que has escrito sigue aquí.',
  /** The button of Publicar (iPhonePublicar, iPadPublicar), shorter than the Mac's: it says the reading time too. */
  copyText: 'Copiar el texto',
  close: 'Cerrar',
  chat: 'Chat',
  commentsHead: 'Comentarios y revisión',
  /** Why a reading stopped, where the Mac's sentence says «este Mac». */
  missing: 'No encontramos {agent} en tu Mac.',
  note: {
    title: 'Comentario sobre',
    placeholder: 'Escribe tu nota…',
    keep: 'Guardar',
    cancel: 'Cancelar',
    ask: 'Mandar a la IA',
  },
  goTo: (name: string) => `Ir a ${name}`,
  accept: 'Aceptar',
  reject: 'Rechazar',
  reply: es.comments.reply,
  resolve: 'Resolver',
  delete: 'Borrar',
  exact: 'Texto exacto',
  troubles: { stale: 'El texto ha cambiado. Vuelve a abrir la hoja.', failed: 'No se pudo guardar el cambio.' },
  /** «Al momento» while it reads the part, and when it cannot. */
  now: {
    get checking() { return say('Mirando [=unit:el|la] {=unit}…'); },
    again: 'Volver a intentarlo',
    get unreadable() { return say('No se pudo mirar [=unit:el|la] {=unit}.'); },
    unsaved: 'Primero se guarda lo que escribiste.',
    /** Said by a screen reader before a piece of «Uno a uno». */
    goes: 'Se quita:',
    comes: 'Se pone:',
  },
  mention: { title: 'Mencionar', empty: 'Esta obra aún no tiene raíces que mencionar.', unread: 'No se pudieron leer las raíces.' },
  /** «Publicar · Parte (III)», and the menu of «⋯» that leads to it. */
  publish: { title: 'Publicar', closeCycle: es.cycleClose.title },
  /** «Insertar»: the board's words for the field that filters the blocks and for the list of parts to link to. */
  insert: { title: 'Insertar', search: 'Buscar un bloque' },
} as const;

/** The close of a cycle: the full screen of the iPhone and the sheet of the iPad. */
export const close = {
  voiceGroup: 'Voz y práctica',
  /** «Parte (III) publicada. Esto es lo que cambió.», `label` with its participle. */
  changed: '{label}. Esto es lo que cambió.',
  savesVersion: 'Al terminar se guarda la versión «{version}».',
  later: es.review.later,
  finish: 'Terminar',
  title: 'Cerrar ciclo',
  get missing() { return say('No se pudo abrir el cierre de [=unit:este|esta] {=unit}.'); },
  get waiting() { return say('Los cambios de [=unit:este|esta] {=unit} los prepara la IA desde tu Mac. Cuando estén, aparecerán aquí.'); },
  prepare: 'Preparar con la IA',
  asking: 'Preguntando a tu Mac…',
  failed: 'No se pudo preparar el cierre. Puedes volver a pedirlo.',
  noTeam: 'La IA no está disponible en tu Mac. Puedes preparar el cierre más tarde.',
  /** The close lives on the Mac: what to say when it cannot be asked. */
  standing: {
    none: 'El cierre lo guarda tu Mac. Conéctalo en Ajustes para cerrar el ciclo desde aquí.',
    away: 'Tu Mac no responde ahora y el cierre lo guarda él. Vuelve a abrirlo cuando se encuentren.',
    slow: 'Tu Mac tarda en contestar y el cierre lo guarda él. Vuelve a abrirlo en un momento.',
    version: 'Tu Mac tiene otra versión de Vivarium. Actualiza la que esté más antigua para cerrar el ciclo desde aquí.',
    otherSpace: 'Tu Mac tiene abierto otro espacio. Abre allí este para cerrar el ciclo desde aquí.',
  },
  version: 'La versión se guarda en tu Mac.',
  noVersions: 'Este espacio no guarda versiones: el cierre no se puede terminar aquí.',
  reasonPlaceholder: es.cycleClose.reason,
  confirmReject: 'Rechazar',
  cancel: 'Cancelar',
} as const;

/** The Mac as the hub of the phone: the pairing sheet, the connection's states and what Ajustes says about them. */
export const hub = {
  scanTitle: 'Conectar con tu Mac',
  scanText: 'En tu Mac, abre Ajustes › Conexiones › «Conectar un iPhone o iPad» y apunta la cámara al código.',
  working: 'Conectando con tu Mac…',
  confirmOnMac: 'Confirma en tu Mac',
  sameCode: 'Debe aparecer el mismo código.',
  cancel: 'Cancelar',
  close: 'Cerrar',
  retry: 'Volver a intentarlo',
  camera: {
    denied: 'Vivarium necesita la cámara para leer el código. Puedes darle permiso en Ajustes del iPhone.',
    allow: 'Permitir la cámara',
  },
  problems: {
    notVivarium: 'Ese código no es de Vivarium.',
    version: 'El código es de otra versión de Vivarium. Actualiza la que esté más antigua.',
    damaged: 'El código está dañado. Pide uno nuevo en tu Mac.',
    expired: 'El código ya caducó. Pide uno nuevo en tu Mac.',
    unreachable: 'No encuentro tu Mac. Comprueba que está encendido y en la misma wifi, o con Tailscale.',
    wrongMac: 'Lo que contesta no es el Mac del código. No se ha conectado nada.',
    refused: 'Tu Mac no aceptó el código. Pide uno nuevo en su pantalla.',
    otherVersion: 'Tu Mac tiene otra versión de Vivarium. Actualiza la que esté más antigua.',
    slow: 'Tu Mac tarda en contestar. Vuelve a intentarlo en un momento.',
    dropped: 'Se ha cortado la conexión con tu Mac. Vuelve a intentarlo.',
    failed: 'No se ha podido conectar. Puedes volver a intentarlo.',
  },
  mac: 'Tu Mac',
  macConnect: 'Conectar',
  state: {
    checking: 'Comprobando…',
    wifi: 'Conectado por la wifi',
    tailscale: 'Conectado por Tailscale',
    offline: 'Sin conexión',
    slow: 'Tarda en contestar',
    version: 'Con otra versión',
    otherSpace: 'Con otro espacio abierto',
    forgotten: 'Sin emparejar',
  },
  welcomeConnected: 'Conectado',
  onTheMac: 'en el Mac',
  claude: 'Claude',
  codex: 'Codex',
  connected: 'Conectada',
  notConnected: 'Sin conectar',
  unknown: '—',
} as const;

/** Keeping this phone and its Mac the same: what Ajustes says in few words, the first copy and the sheet for a text both changed. */
export const sync = {
  upToDate: 'Al día',
  pending: 'Cambios por pasar',
  running: 'Pasando cambios…',
  looking: 'Mirando qué ha cambiado…',
  sending: 'Enviando {done} de {total}',
  merging: 'Esperando al Mac…',
  receiving: 'Recibiendo {done} de {total}',
  choose: { one: 'Hay que elegir en 1 texto', many: 'Hay que elegir en {count} textos' },
  unread: 'No se puede leer lo que espera tu decisión',
  firstCopy: 'Trayendo tus obras desde el Mac…',
  notPassed: 'Cambios sin pasar',
  /** Why nothing passes, when it is not that the Mac is away. */
  link: {
    slow: 'Tu Mac tarda en contestar. Lo que has escrito sigue aquí.',
    version: 'Tu Mac tiene otra versión de Vivarium. Actualiza la que esté más antigua; lo que has escrito sigue aquí.',
    otherSpace: 'Tu Mac tiene abierto otro espacio. No ha pasado nada: lo que has escrito espera aquí a que abra este.',
    forgotten: 'Tu Mac ya no conoce este dispositivo. Vuelve a conectarlo; lo que has escrito sigue aquí.',
  },
  /** Why the last sync did not finish. */
  problems: {
    otherSpace: 'Tu Mac tiene abierto otro espacio. No ha pasado nada: lo que has escrito espera aquí a que abra este.',
    otherCopy:
      'Tu Mac tiene abierta otra copia de este espacio, sin lo último que pasó con este dispositivo. No ha pasado nada: abre allí la copia que lo tiene.',
    noSpace: 'Tu Mac no tiene ningún espacio abierto. Lo que has escrito espera aquí.',
    noVersions: 'El espacio de tu Mac no guarda versiones. Actívalas allí para pasar los cambios.',
    tooBig: 'Hay más por pasar de lo que cabe de una vez. Lo que has escrito sigue aquí.',
    path: 'Tu Mac no puede guardar uno de los archivos. Lo que has escrito sigue aquí.',
    busy: 'Tu Mac está ocupado. Lo que falta pasará la próxima vez.',
    changed: 'Un texto cambió mientras se pasaba. Pasará la próxima vez.',
    dropped: 'Se cortó la conexión con tu Mac. Lo que falta pasará la próxima vez.',
    failed: 'No se han podido pasar los cambios. Lo que has escrito sigue aquí.',
  },
  mark: 'Hay que elegir',
  left: {
    one: '1 archivo no ha pasado',
    many: '{count} archivos no han pasado',
    title: 'Lo que no ha pasado',
    here: 'Aquí',
    onTheMac: 'En el Mac',
    everything: 'Tus archivos',
    more: 'Y {count} más.',
    why: {
      big: 'Pesa más de 64 MB.',
      linked: 'Es un enlace a otro archivo, y los enlaces no pasan.',
      unreadable: 'No se ha podido leer.',
      name: 'Su nombre tiene algo que no se puede guardar en los dos sitios. Con otro nombre pasará.',
      sameName: 'Hay otro que se llama igual, salvo por mayúsculas o tildes. Con otro nombre pasará.',
      many: 'Son demasiados archivos para pasarlos.',
      typing: 'Se está escribiendo ahí. Pasará al terminar.',
      open: 'Cambia de sitio y está abierto. Pasará al cerrarlo.',
      twice: 'Cambió de sitio y podía ser más de uno: están todos. Borra el que sobre.',
      again: 'Cambió mientras pasaba. Pasará la próxima vez.',
      failed: 'No se ha podido guardar.',
    },
    other: 'No ha podido pasar.',
  },
  sheet: {
    title: 'Dos versiones de «{name}»',
    lead: 'Cambiaste el mismo párrafo aquí y en el Mac. No se ha perdido ninguna palabra: elige con cuál seguir. El resto del texto se queda con los cambios de los dos.',
    changed: 'El texto ha cambiado mientras elegías. Mira las dos versiones otra vez.',
    waiting: 'Se están pasando cambios. Lo que has elegido se hará al terminar.',
    hint: 'También puedes cerrar esto y editar el texto para quedarte con las dos.',
    mine: 'Tu versión',
    mac: 'La del Mac',
    unread: 'Tus textos siguen guardados en este dispositivo, sin cambios, pero no se puede leer la lista de lo que queda por elegir.',
    keepMine: 'Quedarme con la mía',
    keepMac: 'Quedarme con la del Mac',
    noMac: 'La versión del Mac no ha llegado todavía; vuelve a intentarlo cuando se conecte.',
    binary: 'No se puede mostrar: elige una de las dos',
    close: 'Cerrar',
    noteTitle: 'Dos versiones de una nota de «{name}»',
    noteLead: 'Cambiaste la misma nota aquí y en el Mac. No se ha perdido nada: elige con cuál seguir.',
    noteHint: 'Si cierras esto, la nota espera aquí hasta que elijas.',
    deletedMine: 'La borraste aquí.',
    deletedMac: 'Se borró en el Mac.',
    noteStatus: { accepted: 'Aceptada', rejected: 'Rechazada', resolved: 'Resuelta' },
  },
} as const;

export const settings = {
  title: 'Ajustes',
  connections: 'Conexiones',
  files: 'Archivos',
  folder: 'Carpeta del espacio de autoría',
  folderAt: 'Archivos › Vivarium',
  done: 'Hecho',
} as const;

/** «Empezar con otro espacio»: what this device holds leaves, to take another space from the Mac. */
export const startOver = {
  row: 'Empezar con otro espacio',
  title: 'Empezar con otro espacio',
  lead: 'Este {device} guarda la copia de un solo espacio. Para traer otro, antes hay que quitar la que tiene. En tu Mac no se borra nada.',
  safe: 'Todo lo que has escrito aquí ya está en tu Mac.',
  lost: 'Esto solo está aquí y se perdería:',
  keep: 'Para conservarlo, abre este espacio en tu Mac y espera a que pase.',
  everything: 'Tus archivos',
  more: 'Y {count} textos más',
  versions: { one: '1 versión sin pasar', many: '{count} versiones sin pasar' },
  requests: { one: '1 petición a la IA sin enviar', many: '{count} peticiones a la IA sin enviar' },
  drafts: { one: '1 árbol a medio empezar', many: '{count} árboles a medio empezar' },
  records: { one: '1 decisión que tu Mac no ha apuntado', many: '{count} decisiones que tu Mac no ha apuntado' },
  same: 'Tu Mac tiene abierto este mismo espacio. Abre allí el otro antes de seguir, o se volverá a copiar este.',
  away: 'Ahora no hay conexión con tu Mac. Las obras del otro espacio llegarán cuando la haya.',
  unread: 'No se ha podido mirar qué falta por pasar, así que no se quita nada. Cierra y vuelve a intentarlo.',
  next: 'Quitar esta copia',
  sure: '¿Quitar la copia de este {device}?',
  noWayBack: 'No se puede deshacer.',
  go: 'Quitar y empezar',
  loseIt: 'Quitar y perder lo que solo está aquí',
  cancel: 'Cancelar',
  ended: {
    busy: 'Se están pasando cambios con tu Mac. Espera a que terminen y vuelve a intentarlo.',
    changed: 'Lo que solo está aquí ha cambiado. Míralo otra vez antes de seguir.',
    failed: 'No se ha podido quitar. Todo sigue como estaba.',
  },
} as const;

/** Raíces: the list, a root's card, a relation, the map, the chronology and the canon. */
export const roots = {
  search: es.roots.search,
  source: es.roots.heading,
  add: 'Añadir',
  create: addToRoot.create,
  other: 'Otras raíces',
  mapTitle: 'Mapa',
  chronologyTitle: es.timeline.title,
  more: 'Más',
  missing: 'No se pudo abrir esta raíz.',
  card: {
    scenesTogether: { get one() { return say('{count} {=scene} en común'); }, get many() { return say('{count} {=scenes} [=scene:juntos|juntas]'); } },
  },
  relation: {
    get canon() { return say('{=Canon} · {document}'); },
    get inSeries() { return either('en la serie', say('en el {=canon}')); },
    get sceneIn() { return say('{count} {=scene} en {groups} {group}'); },
    get scenes() { return say('{count} {=scenes} en {groups} {group}'); },
    draft: 'borrador',
  },
  map: {
    filter: 'Filtrar tipos',
    sheet: 'Detalle',
    close: 'Cerrar',
    openRelation: es.maps.edge.openRelation,
    openRoot: 'Abrir a {name}',
    openThis: 'Abrir la raíz',
    nothing: 'Aún no hay nada que dibujar.',
    types: es.maps.types,
  },
  chronology: {
    planted: 'Hilo que se planta: {name}',
    notDated: 'Sin fecha',
    get published() { return say('[=unit:publicado|publicada]'); },
    draft: 'borrador',
    unsupported: 'Esta obra no cuenta el tiempo.',
    lead: 'Cuándo pasa cada cosa en la obra.',
  },
  canon: {
    attribute: 'Atribuir',
    attributeAi: es.canon.attribute,
    get episodes() { return say('{=Tops}'); },
    unattributed: 'Sin atribuir',
    attributedShare: '{share} atribuido',
    get foot() { return say('El {=canon} se queda en este dispositivo; no se publica ni se copia a la obra.'); },
    results: { one: '1 línea', many: es.canon.results },
    none: es.canon.noResults,
    empty: es.canon.emptyTitle,
    emptyDetail: 'Cuando haya una transcripción en la obra, podrás consultar quién dijo qué, a quién y cuándo.',
  },
} as const;

/** What only the touch screens say on the page of a root, as the board MovilRaices writes it. */
export const rootPageWords = {
  openNow: 'la que tienes abierta',
  remove: 'Quitar',
  more: es.roots.moreRoots,
  newRoot: 'Crear una raíz nueva',
  properties: 'Propiedades',
} as const;

/** The AI through the Mac: the chat, the draft and the queue, in the words of the boards (P7 and P9) and the desktop's chat. */
export const ai = {
  cancel: es.cycleClose.cancel,
  chatPlaceholder: 'Pregunta o pide…',
  askSelection: es.chat.askSelection,
  thinkingLine: es.chat.thinking,
  dictate: 'Dictar',
  send: 'Enviar',
  askDraft: es.drafts.request,
  /** The one line the chat says when it has no Mac to ask. */
  noMac: 'Sin un Mac emparejado, lo que escribas esperará aquí hasta que lo haya.',
  away: 'Tu Mac no responde ahora. Lo que escribas esperará aquí y se enviará cuando se encuentren.',
  slow: 'Tu Mac tarda en contestar. Lo que escribas esperará aquí y se enviará cuando conteste.',
  version: 'Tu Mac tiene otra versión de Vivarium. Lo que escribas esperará aquí hasta que actualices la que esté más antigua.',
  otherSpace: 'Tu Mac tiene abierto otro espacio. Lo que escribas esperará aquí hasta que abra este.',
  noAgent: 'Tu Mac no tiene Claude ni Codex conectados. Lo que escribas esperará aquí.',
  waiting: 'Esperando a tu Mac',
  busy: 'Tu Mac está ocupado. Se enviará en cuanto pueda.',
  refused: 'Tu Mac no pudo hacerlo',
  retry: 'Volver a pedir',
  discard: 'Quitar',
  applyWord: 'Aplicar',
  setAside: 'Descartar',
  reasonPlaceholder: es.chat.rejectReason,
  exact: 'Texto exacto',
  decisionNeedsMac: 'Para decidir hace falta tu Mac: es él quien escribe el cambio.',
  decisionFailed: 'No se pudo guardar la decisión. Tu texto no ha cambiado.',
  stop: 'Detener',
  refusals: {
    busy: 'Tu Mac está en uso ahora mismo.',
    noSpace: 'Tu Mac no tiene abierto este espacio.',
    otherSpace: 'Tu Mac tiene abierto otro espacio.',
    get notFound() { return say('Tu Mac no encuentra [=unit:este|esta] {=unit}.'); },
    stale: 'El texto cambió. Vuelve a pedirlo.',
    get locked() { return say('[=unit:Este|Esta] {=unit} está [=unit:cerrado|cerrada]: no se puede cambiar.'); },
    invalid: 'Tu Mac no pudo hacerlo.',
    bad: 'Tu Mac no pudo hacerlo.',
  },
  draft: {
    title: es.drafts.label,
    close: 'Cerrar',
    askTitle: 'Pedir un borrador',
    direction: '¿Qué debería pasar?',
    ask: 'Pedir',
    writing: 'Tu Mac está escribiendo el borrador…',
    advances: 'Mueve',
    invented: 'Se ha inventado',
    decided: 'Ha decidido sin preguntar',
    accept: 'Aceptar',
    again: 'Otra versión',
    discard: es.drafts.discard,
    failed: 'No se pudo escribir el borrador.',
  },
  /** The other AI entry points of the earlier waves, now asked through the chat. */
  entry: {
    reply: (quote: string, text: string) => `Sobre este comentario mío: «${quote}». ${text}`.trim(),
    send: (quote: string, text: string) => `Mira esta nota mía sobre «${quote}» y dime qué harías: ${text}`.trim(),
  },
  /** The entry points that are not the part's chat: «Pulir mi voz», «Atribuir con la IA» and «Preguntar sobre esta raíz». */
  entries: {
    polishOn: 'Pediste activarlo. {state}',
    polishOff: 'Pediste desactivarlo. {state}',
    chat: 'Chat',
    cancel: 'Cancelar',
    get noPart() { return say('Para preguntar sobre una raíz hace falta [=unit:un|una] {=unit} [=unit:escrito|escrita] en esta obra.'); },
  },
} as const;

/** The header image on the phone and the tablet: what the Mac does with the Finder and a dropped file, these do with Fotos, the
 * camera and Archivos (the board «La imagen de cabecera y lo que te llevas al publicar»). */
export const headerImage = {
  photos: 'Elegir de Fotos',
  camera: 'Hacer una foto',
  files: 'Elegir de Archivos',
  keep: 'Guardar en Fotos',
  cameraDenied: 'Vivarium necesita la cámara para hacer la foto. Puedes darle permiso en Ajustes del {device}.',
  photosDenied: 'Vivarium necesita permiso para añadir a Fotos. Puedes dárselo en Ajustes del {device}.',
};

/** What iPhoneAjustesArbol says that the Mac's «Ajustes del árbol» says otherwise: the phone's sections and its rows. */
export const treeSettingsPage = {
  names: 'Nombres',
  writing: 'Al escribir',
  materialName: 'El material se llama',
  goesOut: 'Qué sale',
  goesOutAll: 'Menos lo que marques «Solo para mí»',
  firm: { masculine: 'Es firme al aprobar el {unit}', feminine: 'Es firme al aprobar la {unit}' },
} as const;

/** The button the phone's «HTML y PDF guardados» adds (MovilLibre): iOS's own share sheet. */
/** «Publicar la obra» on a sheet: its title and button, and what stays on the device when there is only one kind of it. */
export const bookPhone = {
  share: 'Compartir',
  title: 'Publicar la obra',
  save: 'Guardar en HTML y PDF',
  where: 'En Archivos › Vivarium › {folder}.',
  staysOne: 'Se queda aquí {what}.',
  staysMany: 'Se quedan aquí {what}.',
} as const;

/** «Poner una fecha» (MovilLibre, E162), and the line under a span of months that comes back each year. */
export const dating = {
  title: 'Poner una fecha',
  ways: { part: 'Un texto de la obra', day: 'Un día', month: 'Un mes', year: 'Un año o una época', span: 'De… a…' },
  since: 'Desde',
  until: 'Hasta',
  spanWritten: datesCopy.span,
  everyYear: '{name}: de {from} a {to}, cada año.',
  thisMonth: 'Este mes',
  undated: 'Sin fecha',
  putDate: 'Ponerle fecha',
  save: 'Guardar',
  hint: 'También se puede escribir: «marzo», «siglo XVI», «hacia 1920». Vivarium enseña lo que ha entendido antes de guardarlo.',
} as const;

/** What «⋯» offers for a text of a work that comes out together (MovilLibre). */
export const textMenu = { copy: 'Copiar {article} {noun}' } as const;

/** The panel of «Descubrimientos» names the person in its question. */
/** Under the grid of a tree that tells no story (iPadLibreMetricas). */
export const phoneMetrics = { pressToRead: 'Toca un cuadro para leer las frases. Cuenta nombres y alias, sin IA.' } as const;

export const discovered = {
  askLearns: '¿Dónde se entera {name}?',
  askSuspects: '¿Dónde empieza a sospecharlo {name}?',
  // The row of what needs nothing, with its count at the right (iPhoneLibreSabeRecorrido).
  inOrder: 'En orden',
  closed: 'Ya no se esconde',
};

/** The outline of a work that comes out together (LibreOrden). */
export const readingOrder = {
  inOrder: 'en orden de lectura',
  partly: es.outlineViews.ofTotal,
  either: '{a} o {b}',
} as const;

/** What a document of the work says on the phone that the desktop does not. */
export const docsPhone = {
  conflict: 'El archivo ha cambiado desde que se leyó. Se ha vuelto a leer; vuelve a intentarlo.',
  waitsForMac: 'Lo hace el Mac, con la IA',
  missingGuide: 'Todavía no hay una guía de práctica. Escribe una en Tú, o desde el Mac.',
  /** Beside the layer that wins. */
  leads: 'manda',
} as const;
