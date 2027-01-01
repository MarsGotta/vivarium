// The words of the Escaleta on the iPhone and the iPad (P19) that the desktop does not say.
import type { ByGender } from '@ui/copy/es';

/** The words the boards of the touch screens add to the desktop's. */
export const outlineCopy = {
  toOpen: {
    masculine: 'Toca un {noun} para ver sus {units}. {n} de {m}, {done}.',
    feminine: 'Toca una {noun} para ver sus {units}. {n} de {m}, {done}.',
  } satisfies ByGender,
  addUnit: { masculine: 'Añadir un {noun}', feminine: 'Añadir una {noun}' } satisfies ByGender,
  narrates: 'Narra',
  stands: 'Está',
  changeSummary: 'Cambiar el resumen',
  openUnit: { masculine: 'Abrir el {noun}', feminine: 'Abrir la {noun}' } satisfies ByGender,
  publishedOf: '{n} de {m} {units}',
  tapHint: {
    masculine: 'Arrastra para cambiar de sitio lo que no has publicado. Toca una tarjeta para editarlo.',
    feminine: 'Arrastra para cambiar de sitio lo que no has publicado. Toca una tarjeta para editarla.',
  } satisfies ByGender,
  moveTo: 'Pasar a {station}',
  dayHint: 'AAAA-MM-DD',
} as const;
