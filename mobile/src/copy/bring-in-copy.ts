// The words of «Añadir árbol» (P4) on the phone and the tablet that the desktop's bring-in screens do not say: the boards'
// own lines and the copy of the folder picked in Files. Everything the two share comes from the desktop's `es.bringIn`.

import { es } from '@ui/copy/es';

export const bringIn = {
  title: es.library.emptyImport,
  cancel: 'Cancelar',
  change: 'Cambiar',
  choose: 'Elegir una carpeta',
  found: 'Lo que he encontrado',
  foot: 'Nada se mueve ni se borra: lo de antes queda en archivo/. Toca un grupo para ver sus archivos y cambiar dónde va cada uno.',
  detailFoot: 'Vivarium propone dónde va cada archivo; puedes cambiarlo antes de importarlo.',
  bring: { one: 'Importar 1 archivo', many: 'Importar {count} archivos' },
  /** What becomes of the items of a group, as the board writes it: «38 → ramas». */
  becomes: '{count} → {where}',
  where: {
    characters: 'raíces',
    relationships: 'raíces',
    secrets: 'raíces',
    branches: 'ramas',
    bible: 'raíces y documentos',
    graph: 'raíces',
    documents: 'documentos',
  },
  discarded: '{count} · descartado',
  waiting: 'Esperando a tu Mac',
  waitingLine: 'La propuesta y la conversión las hace tu Mac. La copia se queda en este {device} y viaja cuando se encuentren.',
  copying: 'Copiando la carpeta…',
  copied: '{done} de {total} archivos',
  left: { one: 'Un archivo no se copió: {list}.', many: '{count} archivos no se copiaron: {list}.' },
  why: {
    tooBig: 'pesa demasiado',
    notDownloaded: 'aún no está en este dispositivo',
    sameName: 'hay otro al lado con el mismo nombre',
    unreadable: 'no se pudo leer',
  },
  /** Who reads the folder, when it is said why it could not: the Mac does not say which of the two it was. */
  agent: 'La IA de tu Mac',
  notAFolder: 'Esta carpeta no tiene biblia, manuscrito ni tono: Vivarium no sabe traerla. No se ha copiado nada.',
  copyFailed: 'No se ha podido copiar la carpeta. No se ha tocado nada de ella.',
  tooHeavy: 'Esta carpeta ocupa {size} y a tu Mac pueden viajar {limit} como mucho. No se ha copiado nada: saca de ella lo que no haga falta o tráela desde tu Mac.',
  tooManyFiles: 'Con esta carpeta tendrías {count} archivos y a tu Mac pueden viajar {limit} como mucho. No se ha copiado nada: saca de ella lo que no haga falta o tráela desde tu Mac.',
  seePlan: es.bringIn.seePlan,
  iCloud: 'iCloud Drive',
  onMy: 'En mi {device}',
  /** The words of the sheet where she says what a file or an item becomes. */
  sheet: { cancel: 'Cancelar', publishedOn: 'Publicada el…', correct: 'Corregir el nombre', title: 'Corregir el nombre de la obra' },
  both: { title: 'Las dos versiones', close: 'Cerrar' },
} as const;
