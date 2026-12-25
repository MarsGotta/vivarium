import { ChangeDetectionStrategy, Component, computed } from '@angular/core';
import { KiChart, KiInput, KiStat } from '@kimen/angular';
import { es } from '../../copy/es';
import { type Chart, type ChartKind, type Row, chartOf, fieldOf, figureOf, numberOf, withDataRow, withField, withoutLine } from '../../rules/fence';
import { Fenced } from './fenced';

interface Point {
  readonly etiqueta: string;
  readonly valor: number;
}

const TYPES = { barras: 'bar', horizontal: 'bar', lineas: 'line', anillo: 'donut' } as const;
const NAMES: Readonly<Record<ChartKind, string>> = {
  barras: es.insert.blocks.bars.label,
  horizontal: es.insert.blocks.hbars.label,
  lineas: es.insert.blocks.lines.label,
  anillo: es.insert.blocks.ring.label,
  cifra: es.insert.blocks.figure.label,
};

/** A `grafica` fence: a chart of its `datos:`, or one figure. What it cannot read stays in sight as its words. */
@Component({
  selector: 'vv-chart-drawing',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiChart, KiInput, KiStat],
  templateUrl: './chart-drawing.html',
  styleUrl: './drawing.css',
})
export class ChartDrawing extends Fenced {
  protected readonly chart = computed<Chart | null>(() => chartOf(this.text()));
  protected readonly isFigure = computed(() => this.chart()?.kind === 'cifra');
  protected readonly points = computed<Point[]>(() => (this.chart()?.rows ?? []).flatMap((row) => {
    const valor = numberOf(row.value);
    return valor === null || !row.name ? [] : [{ etiqueta: row.name, valor }];
  }));
  protected readonly data = computed(() => ({ rows: this.points().map(({ etiqueta, valor }) => ({ etiqueta, valor })) }));
  protected readonly type = computed(() => {
    const kind = this.chart()?.kind;
    return kind && kind !== 'cifra' ? TYPES[kind] : 'bar';
  });
  protected readonly orientation = computed(() => (this.chart()?.kind === 'horizontal' ? 'horizontal' : 'vertical'));
  protected readonly name = computed(() => NAMES[this.chart()?.kind ?? 'barras']);
  /** The biggest bar is drawn in full moss, the others lighter. */
  protected readonly highlight = computed(() => {
    const bars = this.type() === 'bar' ? this.points() : [];
    return bars.length > 0 ? bars.reduce((most, point) => (point.valor > most.valor ? point : most)).etiqueta : undefined;
  });
  protected readonly x = { field: 'etiqueta', type: 'nominal', title: es.insert.fill.label } as const;
  protected readonly y = { field: 'valor', type: 'quantitative', title: es.insert.fill.value } as const;
  /** The rows of the data and, after them, the empty one the next is written in. */
  protected readonly lines = computed<readonly (Row | { line: null; name: string; value: string })[]>(() => [...(this.chart()?.rows ?? []), { line: null, name: '', value: '' }]);
  protected readonly value = computed(() => fieldOf(this.text(), 'valor') ?? '');
  protected readonly words = computed(() => fieldOf(this.text(), 'texto') ?? '');
  protected readonly figure = computed(() => figureOf(this.value()));
  /** Whether the fence is shown as its words too: what it cannot draw is never out of sight. */
  protected readonly unread = computed(() => {
    const chart = this.chart();
    return !chart || chart.unread || (chart.kind === 'cifra' && this.value() !== '' && !this.figure());
  });

  protected override empty(): boolean {
    const chart = this.chart();
    if (!chart) return false;
    return chart.kind === 'cifra' ? !this.value() && !this.words() : chart.rows.length === 0;
  }

  protected write(key: 'titulo' | 'valor' | 'texto', event: Event): void {
    this.put(withField(this.text(), key, this.typed(event)));
  }

  protected writeRow(at: number, part: 'name' | 'value', event: Event): void {
    const row = this.lines()[at]!;
    const next = { name: row.name, value: row.value, [part]: this.typed(event) };
    if (row.line === null && !next.name && !next.value) return;
    this.put(withDataRow(this.text(), row.line, next.name, next.value));
  }

  protected override tidy(): void {
    const emptied = (this.chart()?.rows ?? []).filter((row) => !row.name && !row.value).reverse();
    if (emptied.length > 0) this.put(emptied.reduce((text, row) => withoutLine(text, row.line), this.text()));
  }
}
