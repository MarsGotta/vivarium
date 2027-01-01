// The reading form of the blocks Vivarium draws (P20), for the phone: a chart, a figure and a form, from the desktop's own reading of
// their fences. Nothing here writes: the block keeps the words the file has. A fence this cannot show whole stays as its words.
import type { DrawnBlockOptions, Drawer } from '../../ui/src/editor/drawn-node';
import { chartOf, figureOf, formOf, numberOf, fieldOf, type Chart } from '../../ui/src/rules/documents/fence';

function make(tag: string, name: string, said = ''): HTMLElement {
  const element = document.createElement(tag);
  element.className = name;
  if (said) element.textContent = said;
  return element;
}

const asWords = (text: string): HTMLElement => make('pre', 'vv-words', text);

function figureParts(text: string): HTMLElement[] | null {
  const said = fieldOf(text, 'valor') ?? '';
  return figureOf(said) ? [make('div', 'vv-figure', said), make('div', 'vv-caption', fieldOf(text, 'texto') ?? '')] : null;
}

/** A name and its value on a line; a bar chart draws the value's share of the largest under them. */
function chartRow(name: string, value: string, share: number | null): HTMLElement {
  const row = make('div', 'vv-row');
  row.append(make('span', 'vv-name', name), make('span', 'vv-value', value));
  if (share === null) return row;
  const bar = make('div', 'vv-bar');
  bar.style.width = `${Math.round(share * 100)}%`;
  row.append(bar);
  return row;
}

function chartParts(chart: Chart): HTMLElement[] {
  const bars = chart.kind === 'barras' || chart.kind === 'horizontal';
  const most = Math.max(0, ...chart.rows.map((row) => numberOf(row.value) ?? 0));
  const rows = chart.rows.map((row) => chartRow(row.name, row.value, bars && most > 0 ? Math.max(0, numberOf(row.value) ?? 0) / most : null));
  return [...(chart.title ? [make('div', 'vv-title', chart.title)] : []), ...rows];
}

function chartReading(text: string): HTMLElement[] | null {
  const chart = chartOf(text);
  if (!chart || chart.unread) return null;
  if (chart.kind === 'cifra') return figureParts(text);
  return chart.rows.length ? chartParts(chart) : null;
}

function formReading(text: string): HTMLElement[] | null {
  const { rows, unread } = formOf(text);
  if (!rows.length || unread.length) return null;
  return rows.map((row) => chartRow(row.name, row.value, null));
}

const drawer =
  (read: (text: string) => HTMLElement[] | null): Drawer =>
  (text) => {
    const element = make('div', 'vv-reading');
    const update = (next: string): void => element.replaceChildren(...(read(next) ?? [asWords(next)]));
    update(text);
    return { element, update };
  };

export const PHONE_DRAWERS: DrawnBlockOptions['drawers'] = { grafica: drawer(chartReading), ficha: drawer(formReading) };
