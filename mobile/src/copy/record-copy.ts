// The words of recording an interview and of a photo of the material, which only the phone and the tablet have (MovilLibre). The
// rest are the Mac's (`es.material`, `es.canon`).

export const recordCopy = {
  record: 'Grabar una entrevista',
  onDevice: 'Se escribe sola, en este dispositivo',
  pause: 'Pausa',
  resume: 'Seguir',
  finish: 'Terminar',
  paused: 'En pausa',
  interrupted: 'Se ha parado. Lo grabado está guardado.',
  refused: 'Vivarium necesita el micrófono para grabar. Puedes darle permiso en Ajustes del {device}.',
  notStarted: 'No se ha podido empezar a grabar.',
  writing: 'Escribiendo lo grabado…',
  unwritten: 'No se ha podido escribir en este {device}. El sonido se guarda y puedes escribirlo tú.',
  unwrittenLine: 'No se ha podido escribir en este dispositivo.',
  typeIt: 'Lo que se dijo',
  notKept: 'No se ha podido guardar. La grabación sigue en este {device}.',
  kept: 'Hay una grabación sin guardar',
  keep: 'Guardarla',
  discard: 'Descartar',
  discardTitle: '¿Descartar la grabación?',
  discardWhy: 'Se borra de este {device} y no se puede recuperar.',
  noPhoto: 'No se ha podido hacer la foto.',
} as const;

/** The second line of a row of the material, and the four ways in of «Añadir material» (MovilMaterial, `iPhoneMaterialAnadir`). */
export const materialRows = {
  pdfOnePage: 'PDF · 1 página',
  pdfPages: 'PDF · {count} páginas',
  page: 'Página web, guardada el {day}',
  file: 'Un archivo',
  fileWhat: 'Texto, subtítulos, PDF o imágenes',
  link: 'Un enlace',
  linkWhat: 'Se guarda el texto de la página',
  photo: 'Una foto',
  more: 'Más',
} as const;

/** What stands where a file of the material that is only on the Mac would be. */
export const elsewhere = {
  title: '«{title}» está en tu Mac',
  why: 'No se subió a la copia. Las citas y los datos sí están aquí.',
} as const;
