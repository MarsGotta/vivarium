// What the settings journeys and the design test share: the Settings window's sections and controls, read and
// driven the way the author does.
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { openSettings, SETTINGS_FILE } from './appearance.mjs';
import { eventually } from './ui.mjs';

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
  await browser.execute((name) => [...document.querySelectorAll('nav button')]
    .find((button) => button.textContent.trim() === name).click(), section);
  await eventually(() => browser.execute((text) => document.querySelector('main').textContent.includes(text), ready),
    Boolean, { message: `the ${section} section showing "${ready}"` });
}

export function sections(browser) {
  return browser.execute(() => [...document.querySelectorAll('nav button')].map((button) => button.textContent.trim()));
}

/** The tasks of «Modelos y salud», each with its model and the models it offers. */
export function taskModels(browser) {
  return browser.execute(() => [...document.querySelectorAll('vv-models-settings ki-select')].map((select) => ({
    task: select.label ?? select.getAttribute('label'),
    value: select.value,
    options: [...select.querySelectorAll('ki-option')].map((option) => option.textContent.trim()),
  })));
}

/** Waits until the models have loaded, and returns them. */
export function loadedModels(browser) {
  return eventually(() => taskModels(browser), (tasks) => tasks.length === 7 && tasks.every(({ value }) => value),
    { message: 'the seven tasks with their models' });
}

/** Opens a task's list and chooses a model in it, as the author does. */
export async function chooseModel(browser, task, model) {
  const open = (name) => browser.execute((label) => {
    const select = [...document.querySelectorAll('vv-models-settings ki-select')]
      .find((item) => (item.label ?? item.getAttribute('label')) === label);
    select.shadowRoot.querySelector('[role="combobox"]').click();
  }, name);
  await open(task);
  await eventually(() => browser.execute((label, name) => {
    const select = [...document.querySelectorAll('vv-models-settings ki-select')]
      .find((item) => (item.label ?? item.getAttribute('label')) === label);
    const option = [...select.shadowRoot.querySelectorAll('[role="option"]')]
      .find((item) => item.textContent.trim() === name);
    option?.click();
    return Boolean(option);
  }, task, model), Boolean, { message: `${model} offered for ${task}` });
}

/** Presses a button of one of the segmented controls of «Apariencia». */
export async function press(browser, group, label) {
  await browser.execute((name, text) => [...document.querySelectorAll(`[role="group"][aria-label="${name}"] button`)]
    .find((button) => button.textContent.trim() === text).click(), group, label);
}

/** How the editor shows its text now: its typeface, its size and the width of its column. */
export function editorText(browser) {
  return browser.execute(() => {
    const prose = getComputedStyle(document.querySelector('.ProseMirror'));
    const column = getComputedStyle(document.querySelector('vv-editor-pane .column'));
    return { family: prose.fontFamily, size: prose.fontSize, width: column.maxWidth };
  });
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
  return browser.execute(() => [...document.querySelectorAll('vv-skills-settings .skill')].map((row) => ({
    name: row.querySelector('.name').textContent.trim(),
    description: row.querySelector('.about .vv-meta').textContent.trim(),
    label: (row.querySelector('ki-select').label ?? row.querySelector('ki-select').getAttribute('label')),
    value: row.querySelector('ki-select').value,
    options: [...row.querySelectorAll('ki-option')].map((option) => option.textContent.trim()),
  })));
}

/** Opens a skill's list and chooses a mode in it, as the author does. */
export async function chooseSkillMode(browser, skill, mode) {
  await browser.execute((name) => {
    const found = [...document.querySelectorAll('vv-skills-settings .skill')]
      .find((row) => row.querySelector('.name').textContent.trim() === name).querySelector('ki-select');
    found.shadowRoot.querySelector('[role="combobox"]').click();
  }, skill);
  await eventually(() => browser.execute((name, text) => {
    const found = [...document.querySelectorAll('vv-skills-settings .skill')]
      .find((row) => row.querySelector('.name').textContent.trim() === name).querySelector('ki-select');
    const option = [...found.shadowRoot.querySelectorAll('[role="option"]')].find((item) => item.textContent.trim() === text);
    option?.click();
    return Boolean(option);
  }, skill, mode), Boolean, { message: `${mode} offered for ${skill}` });
}
