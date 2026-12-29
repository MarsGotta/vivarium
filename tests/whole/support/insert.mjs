// The menu that inserts a block (P20; boards Insertar and InsertarEstados), as the author reads it.
import { page } from './ui.mjs';

/** The blocks the menu offers, by their name; «(off)» after those that cannot be chosen, empty while it is closed. */
export const offered = (browser) =>
  browser.execute(() => (document.querySelector('.slash-menu')?.hidden === false ? [...document.querySelectorAll('.slash-menu [role="option"]')] : []).map((row) => {
    const name = row.querySelector(':scope > span:not(.vv-ins-k)');
    return (name ?? row).textContent.trim() + (row.getAttribute('aria-disabled') ? ' (off)' : '');
  }));

/** The names of the groups, in order. */
export const groups = (browser) => browser.execute(() => [...document.querySelectorAll('.slash-menu .vv-ins-h')].map((title) => title.textContent));

/** The block the keys are on. */
export const chosen = (browser) => browser.execute(() => document.querySelector('.slash-menu [data-active] > span')?.textContent ?? null);

/** Types one letter after the other, as the author does. */
export async function typeKeys(browser, words, gap = 40) {
  for (const letter of words) {
    await page(browser, 'insert', letter);
    await new Promise((done) => setTimeout(done, gap));
  }
}

/** The groups every text has after the ones of its own. */
export const TEXT = ['Texto', 'Título 1', 'Título 2', 'Título 3', 'Título 4', 'Lista', 'Lista numerada', 'Lista de tareas', 'Desplegable', 'Cita', 'Verso', 'Aviso destacado', 'Tabla'];
export const MEDIA = ['Imagen', 'Galería', 'Vídeo', 'Audio', 'Archivo', 'Enlace con vista previa', 'Código'];
export const DATA = ['Vista de raíces', 'Gráfica de barras', 'Gráfica horizontal', 'Gráfica de líneas', 'Gráfica de anillo', 'Cifra', 'Diagrama', 'Ficha para rellenar', 'Fecha'];
