import { say } from './words';

/** What every visual view says the same (ComoSeUsa): its detail, and the line that explains how it is read. */
export const viewsCopy = {
  views: {
    detail: 'Detalle',
    close: 'Cerrar el detalle',
    get openPart() { return say('Abrir [=unit:el|la] {=unit}'); },
    openRoot: 'Abrir la raíz',
    howTo: 'Cómo se usa',
    understood: 'Entendido',
  },
};
