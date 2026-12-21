// Ajustes' mapping over the engine's own payloads (`crates/mobile/examples/settings_payloads.rs`): the models of the tasks as the Mac
// said them, her dictionary and the norm rules, what waits for the Mac, the look, and where «Añadir parte» puts a part.
import type { OutlineView, SpellingSettings, TaskRoute } from '@engine/bindings';

import type { Queued } from '../src/model/ai';
import { isConversation } from '../src/model/entries';
import {
  addLabel,
  addTarget,
  appearanceLabel,
  colorSchemeOf,
  modelChoice,
  modelsCall,
  modelsNote,
  parseAppearance,
  parseRoutes,
  parseText,
  spellingPage,
  spellingReadCall,
  taskRows,
  textMeta,
  toggleLine,
} from '../src/model/settings';
import docOutline from './payloads/doc-outline-tidewater.json';
import away from './payloads/settings/models-away.json';
import codex from './payloads/settings/models-codex.json';
import models from './payloads/settings/models.json';
import queued from './payloads/settings/queued.json';
import spelling from './payloads/settings/spelling.json';

const routes = models as unknown as TaskRoute[];
const queue = queued as unknown as Queued[];
const outline = (docOutline as unknown as { view: { outline: OutlineView } }).view.outline;

describe('«Qué modelo hace cada tarea»', () => {
  it('lists every task with the desktop’s words and what the Mac keeps', () => {
    const rows = taskRows(routes, []);
    expect(rows.map((row) => row.name)).toEqual(['Chat', 'Borrador', 'Revisión', 'Consistencia', 'Cierre de ciclo', 'Migración', 'Comprobar quién está', 'Tareas de fondo']);
    const close = rows.find((row) => row.task === 'close');
    expect(close?.meta).toBe('Opus · Alto');
    expect(close?.model).toBe('opus');
    expect(rows.find((row) => row.task === 'chat')?.meta).toBe('Predeterminado');
    expect(rows.find((row) => row.task === 'chat')?.hint).toBe('La conversación sobre tu texto.');
  });

  it('offers only the desktop’s choices: Codex only where the Mac has it and the task can run on it', () => {
    const plain = taskRows(routes, []);
    expect(plain.find((row) => row.task === 'consistency')?.models.map((option) => option.value)).toEqual(['', 'claude', 'opus', 'sonnet', 'haiku']);
    const withCodex = taskRows(codex as unknown as TaskRoute[], []);
    expect(withCodex.find((row) => row.task === 'consistency')?.models.map((option) => option.label)).toEqual(['Predeterminado (Codex)', 'Claude', 'Opus', 'Sonnet', 'Haiku', 'Codex']);
    // Cierre is a task Codex cannot do: no Codex in its list even when the Mac has it.
    expect(withCodex.find((row) => row.task === 'close')?.models.some((option) => option.value === 'codex')).toBe(false);
    expect(plain[0]?.efforts.map((option) => option.label)).toEqual(['Predeterminado', 'Bajo', 'Medio', 'Alto']);
  });

  it('shows Claude while the Codex the Mac’s file asks for is away, as the runs go', () => {
    const consistency = taskRows(away as unknown as TaskRoute[], []).find((row) => row.task === 'consistency');
    expect(consistency?.model).toBe('claude');
    expect(consistency?.meta).toBe('Claude');
  });

  it('keeps the other half of a route when she changes one, as the desktop’s store does', () => {
    const close = routes.find((route) => route.task === 'close') as TaskRoute;
    expect(modelChoice(close, { model: 'sonnet' })).toEqual({ task: 'close', model: 'sonnet', effort: 'high' });
    expect(modelChoice(close, { effort: '' })).toEqual({ task: 'close', model: 'opus', effort: null });
    expect(modelChoice(close, { model: '' })).toEqual({ task: 'close', model: null, effort: 'high' });
    expect(JSON.parse(modelsCall(modelChoice(close, { effort: 'low' })))).toEqual({ type: 'models', id: '', choice: { task: 'close', model: 'opus', effort: 'low' } });
    expect(JSON.parse(modelsCall(null))).toEqual({ type: 'models', id: '', choice: null });
  });

  it('says what waits for the Mac under its task, and nothing is shown as changed meanwhile', () => {
    const chat = taskRows(routes, queue).find((row) => row.task === 'chat');
    expect(chat?.note).toBe('Pediste Sonnet · Bajo. Esperando a tu Mac');
    expect(chat?.meta).toBe('Predeterminado');
    const busy = queue.map((item) => ({ ...item, reason: 'busy: the author is typing' }));
    expect(taskRows(routes, busy).find((row) => row.task === 'chat')?.note).toBe('Pediste Sonnet · Bajo. Tu Mac está ocupado. Se enviará en cuanto pueda.');
    expect(isConversation('models')).toBe(false);
    expect(isConversation('spelling')).toBe(false);
  });

  it('says why there are no tasks, and when they are what the Mac last said', () => {
    expect(modelsNote('none', false, false)).toBe('Necesita tu Mac: Claude y Codex trabajan en él.');
    expect(modelsNote('away', false, false)).toContain('Aparecerá aquí cuando se encuentren');
    expect(modelsNote('away', true, false)).toContain('esto es lo último que dijo');
    expect(modelsNote('ready', true, true)).toBeNull();
    expect(parseRoutes(JSON.stringify(models))).toHaveLength(8);
    expect(parseRoutes(undefined)).toBeNull();
  });
});

describe('«Ortografía y norma»', () => {
  it('lists her words and the five rules with the desktop’s words', () => {
    const page = spellingPage(spelling as SpellingSettings, []);
    expect(page.words).toEqual(['Tidewater', 'Ciénaga']);
    expect(page.rules.map((rule) => `${rule.label}:${rule.on ? 'sí' : 'no'}`)).toEqual([
      'Raya de diálogo:sí',
      'Comillas angulares:no',
      'Signos de apertura:sí',
      'Puntos suspensivos:sí',
      'Espacios dobles:sí',
    ]);
    expect(page.note).toBeNull();
  });

  it('says her changes count here already while they wait for the Mac', () => {
    expect(spellingPage(spelling as SpellingSettings, queue).note).toBe('Tus cambios ya cuentan en este dispositivo. Esperando a tu Mac');
    expect(JSON.parse(spellingReadCall())).toEqual({ type: 'spelling', id: '', edits: [] });
  });
});

describe('Apariencia, Letra y tamaño', () => {
  it('names the board’s rows as the desktop names its choices', () => {
    expect(appearanceLabel('system')).toBe('Como el sistema');
    expect(appearanceLabel('dark')).toBe('Oscuro');
    expect(textMeta({ font: 'literata', width: 'medium', size: 18 })).toBe('Literata · 18');
    expect(textMeta({ font: 'sans', width: 'medium', size: 20 })).toBe('Sin serifa · 20');
  });

  it('reads the engine’s payloads and tells the app’s scheme', () => {
    expect(parseAppearance('"dark"')).toBe('dark');
    expect(parseAppearance('"sepia"')).toBe('system');
    expect(parseText('{"font":"georgia","width":"wide","size":20}')).toEqual({ font: 'georgia', width: 'wide', size: 20 });
    expect(colorSchemeOf('system')).toBe('auto');
    expect(colorSchemeOf('light')).toBe('light');
  });
});

describe('«Añadir parte» and «Hilos que se ven»', () => {
  it('adds in the column’s last group, of the outline’s unit type, as the desktop’s column does', () => {
    const at = outline.stations.findIndex((station) => station.groups.length > 1);
    const station = outline.stations[at];
    expect(addTarget(outline, at)).toEqual({ parent: station?.groups[station.groups.length - 1]?.id, type: outline.unitType.id });
    expect(addTarget(outline, 99)).toBeNull();
    expect(addLabel(outline)).toBe(`Añadir ${outline.unitType.noun}`);
  });

  it('draws a line or stops drawing it, from what is drawn now', () => {
    const drawn = outline.lines.flatMap((line, at) => (line.shown ? [at] : []));
    const first = outline.lines[drawn[0] ?? 0]?.root ?? '';
    expect(toggleLine(outline, drawn, first)).not.toContain(first);
    expect(toggleLine(outline, [], first)).toEqual([first]);
  });
});
