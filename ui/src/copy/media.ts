// The words of pictures, sounds and films in documents. Re-exported by `es.ts`: every string is read as `es.media.<key>`.
import type { ErrorCode } from '../engine/bindings';

export const mediaCopy = {
  media: {
    heic: 'Esta foto es HEIC y no se puede mostrar. Expórtala como JPEG y añádela otra vez.',
    unsupported: 'Este tipo de archivo no se puede mostrar. Puedes añadir imágenes, audio y vídeo.',
    tooBig: 'Los archivos de más de 50 MB hacen pesadas las versiones de tu carpeta.',
    inBranch: 'Las partes del texto son solo prosa. Puedes añadir imágenes y archivos en tus documentos y en las raíces.',
    failed: 'No se ha podido añadir el archivo. Puedes volver a intentarlo.',
    coverNotSaved: 'No se ha podido guardar la imagen de cabecera. Puedes volver a intentarlo.',
    leftBehind: 'Has abierto otro texto antes de que terminara. El archivo quedó en la carpeta del anterior, sin enlazar.',
    // The block of a picture, a sound or a film, and what its caption says.
    slashItem: 'Imagen o archivo',
    captionLabel: 'Descripción',
    imageCaption: 'Añade una descripción',
    soundCaption: 'Añade un título',
    imageMissing: 'Falta el archivo',
    soundMissing: 'No se encuentra el archivo de audio.',
    filmMissing: 'No se encuentra el archivo de vídeo.',
    openImage: 'Ver la imagen: {alt}',
    openImageNoAlt: 'Ver la imagen',
    viewerLabel: 'Visor de imágenes',
    closeViewer: 'Cerrar el visor',
    playFilm: 'Reproducir el vídeo',
    play: 'Reproducir',
    pause: 'Pausar',
    seek: 'Posición del audio',
    previousImage: 'Imagen anterior',
    nextImage: 'Imagen siguiente',
    removeFromEntry: 'Quitar',
    removeLabel: 'Quitar {name} de la entrada',
    picker: 'Elegir archivos para añadir',
    // An entry of the Cuaderno: its text is a text box, so the files are added as lines of it.
    addToEntry: 'Añadir imagen o archivo',
    entryLabel: 'Imágenes y archivos de la entrada',
    entryHint: 'Se guardan con la entrada.',
    // A picture pasted without a name.
    pasted: 'imagen',
  },
  // The header image of a part: above the text, never in it.
  cover: {
    actions: 'Imagen de cabecera',
    change: 'Cambiar imagen',
    describe: 'Describir',
    remove: 'Quitar',
    describeLabel: 'Descripción de la imagen de cabecera',
    placeholder: 'Describe la imagen',
    menuAdd: 'Añadir imagen de cabecera…',
    menuChange: 'Cambiar imagen de cabecera…',
    publishLine: 'Imagen de cabecera: súbela en Wattpad al principio de la parte',
    reveal: 'Mostrar en el Finder',
    notInPdf: 'El PDF no la lleva: un SVG o un AVIF no cabe en él. El HTML sí.',
  },
} as const;

/** The calm line that says why a file was not added, or null when the refusal is not about the file. */
export function mediaRefusal(code: ErrorCode): string | null {
  switch (code) {
    case 'mediaHeic':
      return mediaCopy.media.heic;
    case 'mediaUnsupported':
      return mediaCopy.media.unsupported;
    case 'mediaTooBig':
      return mediaCopy.media.tooBig;
    case 'mediaInBranch':
      return mediaCopy.media.inBranch;
    default:
      return null;
  }
}
