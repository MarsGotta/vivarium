// Entregas, for the checks that approve a part from it: the list of parts and the buttons of the detail at its right.
import { eventually, openView } from './ui.mjs';

export async function openDeliveries(browser) {
  await openView(browser, 'Calendario');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-calendar vv-delivery-month, vv-calendar .list'))), Boolean, { message: 'Entregas' });
}

/** Opens the detail of the part that is on `day` and presses one of its buttons. */
export async function pressDelivery(browser, day, label) {
  await eventually(() => browser.execute((date, words) => {
    const view = document.querySelector('vv-calendar');
    const detail = view.querySelector('vv-delivery-detail');
    if (!detail) {
      view.querySelector(`[data-date="${date}"] .entry`)?.click();
      return false;
    }
    const button = [...detail.querySelectorAll('ki-button')].find((item) => item.textContent.trim() === words);
    if (!button || button.loading) return false;
    button.click();
    return true;
  }, day, label), Boolean, { message: `«${label}» in Entregas` });
}
