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
    tableTools: 'Tabla',
    addRow: 'Añadir fila debajo',
    removeRow: 'Quitar fila',
    addColumn: 'Añadir columna a la derecha',
    removeColumn: 'Quitar columna',
    removeTable: 'Quitar tabla',
  },
} as const;
