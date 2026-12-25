// The words of the editor's own blocks: the tasks, the controls of a table and what is kept as it is.
// Re-exported by `es.ts`: every string is read as `es.formatting.<key>`.

export const editorCopy = {
  formatting: {
    task: 'Tarea: {text}',
    emptyTask: 'Tarea sin texto',
    tableTools: 'Tabla',
    row: 'Fila',
    column: 'Columna',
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
