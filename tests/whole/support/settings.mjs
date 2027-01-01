// What the settings journeys and the design test share: the Settings window's sections and controls, read and
// driven the way the author does.
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { openSettings, SETTINGS_FILE } from './appearance.mjs';
import { eventually, page } from './ui.mjs';

/** The settings the space keeps, as the file holds them. */
export function savedSettings(space) {
  return JSON.parse(readFileSync(path.join(space, SETTINGS_FILE), 'utf8'));
}

/** Opens the Settings window from the library and goes to one of its sections. */
export async function openSection(browser, section, ready) {
  await openSettings(browser, 'Apariencia');
  await goToSection(browser, section, ready);
}

export async function goToSection(browser, section, ready) {
  await eventually(() => browser.execute((name) => {
    const button = [...document.querySelectorAll('nav button')].find((one) => one.textContent.trim() === name);
    button?.click();
    return Boolean(button);
  }, section), Boolean, { message: `the window with the section ${section}` });
  await eventually(() => browser.execute((text) => document.querySelector('main').textContent.includes(text), ready),
    Boolean, { message: `the ${section} section showing "${ready}"` });
}

/**
 * Waits for the dictation model's row of Salud to be seen. The trees' rows arrive above it when they are read, so it is brought
 * into view each time it is looked for.
 */
export function healthRowsSeen(browser) {
  return eventually(async () => {
    await browser.execute(() => [...document.querySelectorAll('vv-health-settings ki-list-item')].at(-1)?.scrollIntoView({ block: 'nearest' }));
    return page(browser, 'shownText', null);
  }, (shown) => /Modelo (sin descargar|descargado)\./.test(shown), { message: 'the health rows' });
}

export function sections(browser) {
  return browser.execute(() => [...document.querySelectorAll('nav button')].map((button) => button.textContent.trim()));
}

/** The tasks of «Modelos y salud», one row each: its name, the model it holds with the models it offers, and its effort. */
export function taskModels(browser) {
  return browser.execute(() => [...document.querySelectorAll('vv-models-settings .task')].map((row) => {
    const [model, effort] = [...row.querySelectorAll('ki-select')];
    const options = (select) => [...select.querySelectorAll('ki-option')].map((option) => option.textContent.trim());
    return {
      task: row.querySelector('.name').textContent.trim(),
      value: model.value,
      options: options(model),
      effort: effort.value,
      efforts: options(effort),
    };
  }));
}

/** The eight tasks of «Modelos y salud», in their order. */
export const TASKS = ['Chat', 'Borrador', 'Revisar · Escritura y Corrección', 'Revisar · Historia', 'Cierre de ciclo', 'Migración', 'Comprobar quién está', 'Tareas de fondo'];

/** Waits until the models have loaded, and returns them. */
export function loadedModels(browser) {
  return eventually(() => taskModels(browser), (tasks) => tasks.length === TASKS.length, { message: 'the eight tasks with their models' });
}

/** Opens a select of «Modelos y salud» by its label («Modelo de Revisión», «Esfuerzo de Chat») and chooses an option in it. */
export async function chooseModel(browser, label, option) {
  await eventually(() => browser.execute((text) => [...document.querySelectorAll('vv-models-settings ki-select')]
    .find((item) => (item.label ?? item.getAttribute('label')) === text)?.shadowRoot?.querySelector('[role="combobox"]') != null, label),
  Boolean, { message: `${label} drawn` });
  await browser.execute((text) => [...document.querySelectorAll('vv-models-settings ki-select')]
    .find((item) => (item.label ?? item.getAttribute('label')) === text).shadowRoot.querySelector('[role="combobox"]').click(), label);
  await eventually(() => browser.execute((text, name) => {
    const select = [...document.querySelectorAll('vv-models-settings ki-select')]
      .find((item) => (item.label ?? item.getAttribute('label')) === text);
    const found = [...select.shadowRoot.querySelectorAll('[role="option"]')].find((item) => item.textContent.trim() === name);
    found?.click();
    return Boolean(found);
  }, label, option), Boolean, { message: `${option} offered for ${label}` });
}

/** Presses a button of one of the segmented controls of «Apariencia». */
export async function press(browser, group, label) {
  await browser.execute((name, text) => [...document.querySelectorAll(`ki-segmented-control[label="${name}"] ki-segment`)]
    .find((segment) => segment.textContent.trim() === text).shadowRoot.querySelector('button').click(), group, label);
}

/** How the editor shows its text now: its typeface, its size and the width of its column. */
/** The size of the text as Ajustes shows it, in percent. */
export const zoomShown = (browser) => browser.execute(() => Number(document.querySelector('vv-appearance-settings ki-slider').value));

/** Moves the thumb of «Tamaño» with the arrow keys, one step of 10 % each, as many presses as it takes, in a row. */
export async function zoomTo(browser, percent) {
  await browser.execute((percent) => {
    const slider = document.querySelector('vv-appearance-settings ki-slider');
    const steps = (percent - Number(slider.value)) / 10;
    const thumb = slider.shadowRoot.querySelector('[part~="thumb"]');
    thumb.focus();
    const key = steps > 0 ? 'ArrowRight' : 'ArrowLeft';
    for (let press = 0; press < Math.abs(steps); press++) thumb.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, composed: true, cancelable: true }));
  }, percent);
}

/** How far the window is zoomed: the web view's pixels to each CSS pixel, less the screen's own. */
export function windowZoom(browser) {
  return browser.execute(async () => devicePixelRatio / await window.__TAURI_INTERNALS__.invoke('plugin:window|scale_factor', { label: 'main' }));
}

export async function editorText(browser) {
  const zoom = await windowZoom(browser);
  const text = await browser.execute(() => {
    const prose = getComputedStyle(document.querySelector('.ProseMirror'));
    const column = getComputedStyle(document.querySelector('vv-editor-pane .column'));
    return { family: prose.fontFamily, size: prose.fontSize, width: column.maxWidth };
  });
  return { ...text, zoom: Math.round(zoom * 1000) / 1000 };
}

/**
 * Puts a fake Codex beside the fake Claude, signed in with ChatGPT. It records the prompt of each run it is
 * given, and never reaches a model.
 */
export function installCodex(claude, state = 'connected', proposals = [], extra = {}) {
  const folder = path.dirname(claude.env.SHELL);
  const script = readFileSync(new URL('./fake-codex.mjs', import.meta.url), 'utf8');
  writeFileSync(path.join(folder, 'codex'), `#!${process.execPath}\n${script}`, { mode: 0o700 });
  writeFileSync(path.join(folder, 'codex.json'), JSON.stringify({ state, proposals, ...extra }));
  return {
    /** Gives it other orders from its next run on. */
    set: (next) => writeFileSync(path.join(folder, 'codex.json'), JSON.stringify({ state, proposals, ...extra, ...next })),
    /** Lets the first `runs` held runs end, or every one. */
    letRuns: (runs) => writeFileSync(path.join(folder, 'codex-let'), String(runs)),
    finish: () => writeFileSync(path.join(folder, 'codex-finish'), ''),
    /** The prompt of the run Codex was given, or null when it was not run. */
    prompt: () => (existsSync(path.join(folder, 'codex-run')) ? readFileSync(path.join(folder, 'codex-run'), 'utf8') : null),
    /** The developer instructions of the run (the stable part of a chat turn's context), or null. */
    instructions: () => (existsSync(path.join(folder, 'codex-instructions')) ? readFileSync(path.join(folder, 'codex-instructions'), 'utf8') : null),
    /** The whole argument list the run was given. */
    args: () => (existsSync(path.join(folder, 'codex-args')) ? JSON.parse(readFileSync(path.join(folder, 'codex-args'), 'utf8')) : null),
  };
}

/** The skills of the «Skills» section, each with its mode as the list shows it. */
export function skillRows(browser) {
  return browser.execute(() => [...document.querySelectorAll('vv-skills-settings section > .skill')].map((row) => ({
    name: row.querySelector('.name').textContent.trim(),
    description: row.querySelector('.about .vv-meta').textContent.trim(),
    label: (row.querySelector('ki-select').label ?? row.querySelector('ki-select').getAttribute('label')),
    value: row.querySelector('ki-select').value,
    options: [...row.querySelectorAll('ki-option')].map((option) => option.textContent.trim()),
  })));
}

/** The names of the skills in the folded group «Ocultas (N)», and the group's title; null when there is no group. */
export function hiddenSkills(browser) {
  return browser.execute(() => {
    const group = document.querySelector('vv-skills-settings .hidden-group');
    if (!group) return null;
    return { title: group.getAttribute('summary') ?? group.summary, names: [...group.querySelectorAll('.skill .name')].map((name) => name.textContent.trim()) };
  });
}

/** Presses «Ocultar» or «Mostrar» on a skill's row, wherever it is. */
export async function toggleSkill(browser, skill, word) {
  await eventually(() => browser.execute((name, text) => {
    const row = [...document.querySelectorAll('vv-skills-settings .skill')].find((found) => found.querySelector('.name').textContent.trim() === name);
    const button = row && [...row.querySelectorAll('ki-button')].find((found) => found.textContent.trim() === text);
    button?.click();
    return Boolean(button);
  }, skill, word), Boolean, { message: `${word} pressed for ${skill}` });
}

/** Opens a skill's list and chooses a mode in it, as the author does. */
export async function chooseSkillMode(browser, skill, mode) {
  await browser.execute((name) => {
    const found = [...document.querySelectorAll('vv-skills-settings section > .skill')]
      .find((row) => row.querySelector('.name').textContent.trim() === name).querySelector('ki-select');
    found.shadowRoot.querySelector('[role="combobox"]').click();
  }, skill);
  await eventually(() => browser.execute((name, text) => {
    const found = [...document.querySelectorAll('vv-skills-settings section > .skill')]
      .find((row) => row.querySelector('.name').textContent.trim() === name).querySelector('ki-select');
    const option = [...found.shadowRoot.querySelectorAll('[role="option"]')].find((item) => item.textContent.trim() === text);
    option?.click();
    return Boolean(option);
  }, skill, mode), Boolean, { message: `${mode} offered for ${skill}` });
}

/**
 * Shows the Connections screen of the main window the way the author does since the library header has no «Conexiones»: from
 * Ajustes › Conexiones, then back in the main window.
 */
export async function openConnectionsScreen(browser) {
  await openSection(browser, 'Conexiones', 'Vivarium nunca lee ni guarda las credenciales');
  await browser.execute(() => [...document.querySelectorAll('vv-connections-settings ki-button')]
    .find((button) => button.textContent.includes('Ver las conexiones')).click());
  await browser.switchToWindow('main');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-connections'))), Boolean, { message: 'the Connections screen' });
}
