import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { launchApp } from './app.mjs';
import { fakeClaude, waitForText } from './claude-review.mjs';
import { eventually, page } from './ui.mjs';

export const title = 'Las noches largas';

export function authorSession(state = 'signedOut') {
  const settings = mkdtempSync(path.join(tmpdir(), 'vivarium-onboarding-'));
  const fake = fakeClaude({ state, review: 'new-tree' });
  return {
    setConnection: (connection) => fake.set(connection, 'new-tree'),
    resume: fake.resume,
    finish: fake.finish,
    launch: (picked, folder, appearance) => launchApp(folder, { appearance, env: {
      ...fake.env,
      VIVARIUM_DEBUG_SPACE_SETTINGS: path.join(settings, 'author.json'),
      VIVARIUM_DEBUG_PICK_FOLDER: picked,
    } }),
    close() {
      fake.close();
      rmSync(settings, { recursive: true, force: true });
    },
  };
}

export async function click(browser, name) {
  await eventually(async () => {
    const ready = await browser.execute((expected) => {
      const normalized = (text) => text?.trim().replace(/\s+/g, ' ');
      return [...document.querySelectorAll('button, ki-button, ki-icon-button')].some((button) => {
        if (button.closest('[inert]') || button.disabled || button.loading) return false;
        if (button.localName.startsWith('ki-') && !button.shadowRoot?.querySelector('button:not([disabled])')) return false;
        const names = [button.getAttribute('label'), button.textContent, button.querySelector('strong')?.textContent];
        return names.some((label) => normalized(label) === expected);
      });
    }, name);
    return ready && page(browser, 'click', name);
  }, Boolean, { message: name });
}

export async function typeIn(browser, selector, text) {
  await eventually(() => browser.execute((target, value) => {
    const host = document.querySelector(target);
    const input = host?.shadowRoot?.querySelector('input, textarea') ?? host;
    if (!input || !('value' in input)) return false;
    input.focus();
    input.value = value;
    input.dispatchEvent(new Event('input', { bubbles: true, composed: true }));
    return true;
  }, selector, text), Boolean, { message: selector });
}

export async function welcome(browser, connected = false) {
  await waitForText(browser, 'Markdown en tu carpeta');
  await click(browser, 'Empezar');
  if (connected) await waitForText(browser, 'Conectada');
  await click(browser, connected ? 'Continuar' : 'Seguir sin IA');
  await waitForText(browser, 'Tu espacio de autoría');
}

export async function existingSpace(browser, { versions = false } = {}) {
  await click(browser, 'Usar una carpeta que ya tengo');
  await click(browser, 'Cambiar…');
  await waitForText(browser, 'Lo que hay en esta carpeta');
  // The box starts checked, as the drawing has it; the author unchecks it to keep no versions.
  if (!versions) await browser.execute(() => document.querySelector('vv-author-space ki-checkbox').click());
  await click(browser, 'Abrir el espacio');
}

export async function treeDetails(browser, name = title) {
  const empty = await page(browser, 'find', 'Empezar un árbol', 'library');
  await click(browser, empty.length ? 'Empezar un árbol' : 'Nuevo árbol');
  await typeIn(browser, 'vv-new-tree ki-input', name);
}

export async function sendIdea(browser) {
  await typeIn(browser, 'vv-new-tree .conversation ki-prompt-input', 'Una farera se queda en el faro.');
  await eventually(() => browser.execute(() => {
    const send = document.querySelector('vv-new-tree ki-prompt-input')?.shadowRoot?.querySelector('[part~="send"]');
    if (!send || send.disabled) return false;
    send.click();
    return true;
  }), Boolean, { message: 'sending the first idea' });
  await waitForText(browser, 'La abuela');
  await waitForText(browser, 'La nieta');
}
