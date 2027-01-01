// The words of the Cuaderno tab and of the pages that hang from Tú, as `design/mobile/` draws them. Words the desktop already has
// (the months, the states of a decision, the findings of Salud) come from the desktop's own copy through its rules.

import { es } from '@ui/copy/es';

export const notebook = {
  title: 'Cuaderno',
  memory: es.navigator.memory,
  tracking: 'Seguimiento',
  decisions: es.notebook.sections.decision.name,
  revisions: es.notebook.sections.revision.name,
  notes: 'Notas',
  deliveries: es.calendar.title,
  metrics: 'Métricas',
  back: 'Cuaderno',
  failed: es.notebook.loadFailed,
} as const;

export const decisionsCopy = {
  new: 'Nueva decisión',
} as const;

export const notesCopy = {
  /** The button of the empty page on the phone (iPhoneNotasVacia). */
  writeOne: 'Escribir una nota',
} as const;

export const voiceCopy = {
  title: 'Tu voz',
  back: 'Tú',
  tabs: { current: 'Actual', ideal: 'Ideal', distance: 'Distancia' },
  polish: es.voice.polish,
  polishNeeds: 'Necesita tu Mac: Claude y Codex trabajan en él.',
  blocked: 'Una obra usa ya el nombre de la carpeta de la voz, así que no se puede guardar.',
  failed: 'No se ha podido leer tu voz.',
} as const;

export const healthCopy = {
  title: 'Salud',
  one: 'Salud · 1 aviso',
  many: 'Salud · {n} avisos',
  rowOne: '1 aviso',
  rowMany: '{n} avisos',
  note: 'Solo aparece cuando algo pide arreglo. No mira redes/ ni marca/.',
  nothing: 'Nada pide arreglo.',
  close: 'Cerrar',
  choose: 'Elegir de quién es',
  failed: 'No se ha podido leer la salud del proyecto.',
} as const;
