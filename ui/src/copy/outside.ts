// What the author reads when another program changed her files (E16, CambiosFuera). Re-exported by `es.ts`: every string is read
// as `es.outside.<key>` and `es.outsideFiles.<key>`.
import type { ByGender } from './gender';
import { say } from './words';

export const outsideCopy = {
  /** The only case that asks: she has text unsaved in the file the other program changed. «La» is the version. */
  outside: {
    title: 'Hay dos versiones de {label}',
    article: { masculine: 'El', feminine: 'La' } satisfies ByGender,
    edited: { masculine: 'Lo', feminine: 'La' } satisfies ByGender,
    body: '{It} cambiaste aquí y también fuera, {at}. Elige con cuál sigues.',
    // Said only where it is true: the space keeps versions, and both texts are in one before the author picks.
    bodyKept: '{It} cambiaste aquí y también fuera, {at}. Las dos se guardan: elige con cuál sigues.',
    atMany: 'a las {time}',
    atOne: 'a la {time}',
    followOutside: 'Seguir con la de fuera',
    keepMine: 'Mantener la mía',
    diff: 'Ver diferencias',
    hideDiff: 'Ocultar diferencias',
    outsideColumn: 'Fuera de Vivarium',
    mineColumn: 'La tuya',
    noDifferences: 'No se ve ninguna diferencia en el texto.',
    unreadable: 'No se pudo leer la versión de fuera.',
  },
  /** The notice of what changed outside, which asks nothing. */
  outsideFiles: {
    region: 'Cambios hechos fuera de Vivarium',
    close: 'Cerrar el aviso',
    closeList: 'Cerrar la lista',
    changedOne: '{name} ha cambiado fuera de Vivarium',
    changedOther: '1 archivo ha cambiado fuera de Vivarium',
    changedMany: '{count} archivos han cambiado fuera de Vivarium',
    upToDateOne: 'Aquí ya está al día.',
    upToDateMany: 'Aquí ya están al día.',
    upToDateKept: 'Aquí ya están al día, y hay una versión de antes.',
    openOne: { masculine: 'Este {noun} ha cambiado fuera', feminine: 'Esta {noun} ha cambiado fuera' } satisfies ByGender,
    marked: 'Lo nuevo está marcado. Se apaga solo.',
    missing: '{name} ya no está en su carpeta',
    missingWhy: { masculine: 'Lo borraron o lo movieron fuera de Vivarium.', feminine: 'La borraron o la movieron fuera de Vivarium.' } satisfies ByGender,
    recover: { masculine: 'Recuperarlo', feminine: 'Recuperarla' } satisfies ByGender,
    leaveOut: { masculine: 'Quitarlo del árbol', feminine: 'Quitarla del árbol' } satisfies ByGender,
    renamed: '{name} tiene otro nombre de archivo',
    renamedWhy: { masculine: 'Sigue siendo el mismo {noun}. Nada se ha roto.', feminine: 'Sigue siendo la misma {noun}. Nada se ha roto.' } satisfies ByGender,
    unreadable: '{name} no se puede leer',
    unreadableWhy: {
      masculine: 'Algo se quedó a medias al cambiarlo fuera. Mientras, ves la última versión buena.',
      feminine: 'Algo se quedó a medias al cambiarla fuera. Mientras, ves la última versión buena.',
    } satisfies ByGender,
    reveal: 'Mostrar en el Finder',
    useGood: 'Usar la última buena',
    see: 'Ver',
    seeChanges: 'Ver qué cambió',
    hide: 'Ocultar',
    open: 'Abrir',
    takeBack: 'Volver a la de antes',
    seeAll: 'Ver los {count}',
    lineOne: '1 cambio de fuera',
    lineMany: '{count} cambios de fuera',
    failed: 'No se ha podido. El archivo sigue como estaba.',
    noPassages: 'No se ve ninguna diferencia en el texto.',
    unread: 'No se ha podido leer lo que cambió.',
    field: '{label}: ',
    /** What became of each file, beside its name in the list. */
    states: {
      changed: { masculine: 'cambiado', feminine: 'cambiada' } satisfies ByGender,
      new: { masculine: 'nuevo', feminine: 'nueva' } satisfies ByGender,
      missing: { masculine: 'no está', feminine: 'no está' } satisfies ByGender,
      renamed: { masculine: 'con otro nombre', feminine: 'con otro nombre' } satisfies ByGender,
      unreadable: { masculine: 'no se puede leer', feminine: 'no se puede leer' } satisfies ByGender,
    },
    /** What a text of the work is, when its kind has no word of its own in the kit. */
    nouns: { root: 'raíz', document: 'documento', entry: 'entrada', file: 'archivo' },
    /** The fields of a part's header, in words; any other is `otherField`. */
    fields: { title: 'Título', description: 'Resumen', tags: 'Etiquetas', sources: 'Fuentes', 'x-vivarium-connections': 'Conexiones', 'x-vivarium-planned': 'Día previsto', get 'x-vivarium-day'() { return say('Fecha en [=story:el|la] {=story}'); } },
    otherField: 'Otro dato',
    /** The documents of the work as a sentence names them; one with a name of the author's own goes between quotes. */
    documents: { zeed: 'la Semilla', tone: 'el Tono', outline: 'la Escaleta', whereWeAre: '«Dónde estamos»' },
    documentGenders: { zeed: 'feminine', tone: 'masculine', outline: 'feminine', whereWeAre: 'masculine' },
    ownName: '«{name}»',
  },
} as const;
