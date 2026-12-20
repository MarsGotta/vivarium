// The editor's formatting: the «/» menu and the controls of a table.
// Re-exported by `es.ts`: every string is read as `es.formatting.<key>`.

export const editorCopy = {
  formatting: {
    slashLabel: 'Insertar o dar formato',
    slashEmpty: 'Nada con ese nombre',
    text: 'Texto',
    heading1: 'Título 1',
    heading2: 'Título 2',
    heading3: 'Título 3',
    bulletList: 'Lista',
    orderedList: 'Lista numerada',
    taskList: 'Lista de tareas',
    quote: 'Cita',
    table: 'Tabla',
    codeBlock: 'Bloque de código',
    separator: 'Separador',
    sceneChange: 'Cambio de escena',
    // The «/» menu of a part (PropEstados «El menú «/» junto al cursor»): a comment on the line and a draft where it is.
    comment: 'Comentario',
    draftHere: 'Pedir un borrador aquí',
    draftNeedsAi: 'Para pedir un borrador, conecta Claude o Codex en Ajustes › Conexiones.',
    tableTools: 'Tabla',
    addRow: 'Añadir fila debajo',
    removeRow: 'Quitar fila',
    addColumn: 'Añadir columna a la derecha',
    removeColumn: 'Quitar columna',
    removeTable: 'Quitar tabla',
    // Said on hover over a block the editor shows as it is and does not edit; its bytes are kept.
    // An HTML comment of the file is edited here as raw text, and saved just as it is typed.
    commentField: {
      title: 'Comentario del archivo. Púlsalo para editarlo como texto sin formato; se guarda tal cual lo escribes.',
      label: 'Texto del comentario',
      invalid: 'Un comentario empieza por «<!--», acaba en «-->» y no tiene líneas en blanco. Hasta entonces no se guarda.',
    },
    locked: {
      html: 'Es HTML o un comentario del archivo. Se conserva tal cual; se cambia en el propio archivo.',
      definition: 'Es una definición del archivo, como una nota al pie. Se conserva tal cual.',
      setext: 'Es un título subrayado a la antigua. Se conserva tal cual; con «#» se escribe como título.',
      hardBreak: 'Tiene saltos de línea forzados que el editor no podría escribir igual. Se conserva tal cual.',
      dash: 'Empieza por un guion, como una línea de diálogo. Se conserva tal cual; la comprobación de normas puede proponer la raya.',
      code: 'Es código por sangría. Se conserva tal cual.',
      other: 'El editor no puede mostrar este bloque sin cambiarlo. Se conserva tal cual.',
    },
  },
} as const;
