// The menu that inserts a block (P20): each block with its name, what it is for and the words it is also found by, and what
// the menu says when it finds none. Re-exported by `es.ts`: every string is read as `es.insert.<key>`.
import type { ByGender } from './gender';
import { say } from './words';

/** What the menu says of one block. `like` are other words it is found by. */
interface BlockWords {
  readonly label: string;
  readonly what: string;
  readonly like?: string;
}

const block = (label: string, what: string, like?: string): BlockWords => ({ label, what, like });

export const insertCopy = {
  insert: {
    menu: 'Insertar un bloque',
    placeholder: 'Escribe para buscar',
    move: 'mover',
    choose: 'insertar',
    close: 'cerrar',
    published: 'Se copia al publicar.',
    unpublished: 'No sale al publicar.',
    // The titles of the groups. The first one is the kit's own words where the kit has them.
    groups: { work: 'Para la obra', recent: 'Lo último que usaste', text: 'Texto', files: 'Imagen y archivos', data: 'Datos y gráficas', help: 'Con ayuda' },
    blocks: {
      get scene() { return block(say('{=Jump}'), 'Separa dos momentos de {same}.', 'salto asteriscos'); },
      mention: block('Mencionar una raíz', 'Escribe el nombre de una raíz y la enlaza sola.', 'nombre personaje lugar arroba'),
      root: block('Crear una raíz', 'Abre una raíz nueva sin salir de lo que escribes.', 'nueva ficha'),
      part: block('Enlazar a {one}', 'Un enlace que lleva a {other} del árbol.', 'referencia rama vinculo'),
      comment: block('Comentario para mí', 'Una nota tuya al margen de la línea.', 'nota apunte'),
      text: block('Texto', 'Un párrafo normal.', 'parrafo'),
      h1: block('Título 1', 'El título más grande.', 'encabezado h1'),
      h2: block('Título 2', 'Un título de sección.', 'encabezado h2'),
      h3: block('Título 3', 'Un título dentro de una sección.', 'encabezado h3'),
      h4: block('Título 4', 'El título más pequeño.', 'encabezado h4'),
      bullet: block('Lista', 'Una lista con puntos.', 'viñetas'),
      ordered: block('Lista numerada', 'Una lista con números.', 'pasos orden'),
      task: block('Lista de tareas', 'Una lista con casillas para marcar.', 'pendientes checklist casillas'),
      details: block('Desplegable', 'Una línea que esconde texto hasta que la abres.', 'plegar ocultar'),
      quote: block('Cita', 'Un texto que no es tuyo, o que quieres apartar.', 'blockquote'),
      verse: block('Verso', 'Un verso por línea; una línea en blanco, otra estrofa.', 'poema estrofa poesia'),
      notice: block('Aviso destacado', 'Una nota con fondo de color, para que no se te pase.', 'callout nota recuadro'),
      table: block('Tabla', 'Filas y columnas para ordenar datos.', 'cuadro'),
      rule: block('Separador', 'Una raya que divide el texto.', 'linea divisor'),
      image: block('Imagen', 'Una foto o un dibujo guardado junto al texto.', 'dibujo foto ilustracion'),
      gallery: block('Galería', 'Varias imágenes seguidas.', 'fotos carrusel'),
      video: block('Vídeo', 'Un vídeo guardado junto al texto.', 'pelicula'),
      audio: block('Audio', 'Un sonido guardado junto al texto.', 'musica cancion grabacion'),
      file: block('Archivo', 'Un documento guardado junto al texto.', 'pdf adjunto documento'),
      link: block('Enlace con vista previa', 'La dirección de una página, en una tarjeta.', 'web url marcador'),
      code: block('Código', 'Texto tal cual, con letra de máquina.', 'programa'),
      view: block('Vista de raíces', 'Tus raíces de un tipo, en tabla, tablero, galería o calendario.', 'base de datos tablero calendario'),
      bars: block('Gráfica de barras', 'Compara cantidades con barras de pie.', 'columnas'),
      hbars: block('Gráfica horizontal', 'Compara cantidades con barras tumbadas.', 'barras'),
      lines: block('Gráfica de líneas', 'Enseña cómo cambia algo.', 'evolucion'),
      ring: block('Gráfica de anillo', 'Reparte un total en partes.', 'tarta circular porcentaje'),
      figure: block('Cifra', 'Un número grande con lo que cuenta.', 'numero dato'),
      diagram: block('Diagrama', 'Pasos unidos con flechas.', 'esquema mermaid flujo'),
      form: block('Ficha para rellenar', 'Preguntas que respondes tú, una por línea.', 'formulario campos'),
      date: block('Fecha', 'Una fecha escrita.', 'dia calendario hoy'),
      draft: block('Pedir un borrador aquí', 'Explicas qué pasa y la IA lo escribe como propuesta.', 'escribir'),
      ask: block('Preguntar a la IA', 'Abre la conversación del panel.', 'chat equipo'),
      dictate: block('Dictar', 'Hablas y se escribe.', 'voz microfono'),
    },
    // What is written is called by the kit («parte», «capítulo»…): these agree with its noun, and a branch is one where there is none.
    one: { masculine: 'un {noun}', feminine: 'una {noun}' } satisfies ByGender,
    other: { masculine: 'otro {noun}', feminine: 'otra {noun}' } satisfies ByGender,
    same: { masculine: 'el mismo {noun}', feminine: 'la misma {noun}' } satisfies ByGender,
    branch: 'rama',
    // What the menu offers when no block is called what the author typed.
    none: 'Ningún bloque se llama «{name}».',
    createRoot: 'Crear la raíz «{name}»…',
    leave: 'Dejarlo como texto',
    needsAi: 'Para los dos primeros hace falta una IA.',
    needsAiOne: 'Para el primero hace falta una IA.',
    connect: 'Conectar',
    // The second step of «Vista de raíces».
    whichRoots: 'Qué raíces',
    whichForm: 'En qué forma',
    forms: { tabla: 'Tabla', tablero: 'Tablero', galeria: 'Galería', calendario: 'Calendario' },
    // The mark a block that is not published wears inside a part.
    onlyMeMark: 'Solo para mí · no sale al publicar',
    goesOutMark: 'Sale al publicar',
    workMark: 'No sale al publicar',
    // What «Copiar para publicar» left out, in its notice.
    copiedWithout: 'Texto copiado, sin {blocks}',
    // The same of files that are saved, after what is said of them.
    savedWithout: '{saved}, sin {blocks}',
    and: ' y ',
    // Added when the files do hold everything the clipboard could not.
    inFile: '{notice}: va en el HTML y el PDF',
    inFiles: '{notice}: van en el HTML y el PDF',
    left: {
      tasks: ['lista de tareas', 'listas de tareas'],
      fold: ['desplegable', 'desplegables'],
      notice: ['aviso', 'avisos'],
      table: ['tabla', 'tablas'],
      image: ['imagen', 'imágenes'],
      gallery: ['galería', 'galerías'],
      video: ['vídeo', 'vídeos'],
      audio: ['audio', 'audios'],
      file: ['archivo', 'archivos'],
      link: ['enlace', 'enlaces'],
      get reference(): [string, string] { return [say('enlace a [=unit:otro|otra] {=unit}'), say('enlaces a [=unit:otros|otras] {=units}')]; },
      code: ['bloque de código', 'bloques de código'],
      view: ['vista de raíces', 'vistas de raíces'],
      chart: ['gráfica', 'gráficas'],
      figure: ['cifra', 'cifras'],
      diagram: ['diagrama', 'diagramas'],
      form: ['ficha', 'fichas'],
    },
    foldTitle: 'Título del desplegable',
    openFold: 'Abrir el desplegable',
    closeFold: 'Cerrar el desplegable',
    // The picture still to be put in its place.
    dropPicture: 'Arrastra una imagen, pégala o',
    chooseFile: 'Elegir archivo',
    // What is asked while a drawn block is filled in, with the words the file keeps.
    fill: { title: 'Título', label: 'Etiqueta', value: 'Valor', text: 'Texto', field: 'Campo', empty: '… sin rellenar', address: 'Enlace', date: 'Fecha' },
  },
} as const;
