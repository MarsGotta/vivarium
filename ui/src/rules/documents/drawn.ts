// Plain TypeScript, no framework: what a drawn block holds when it is first inserted, as the words the file keeps.
import type { InsertId } from '../writing/insert';

const chart = (kind: string): string => `tipo: ${kind}\ntitulo: \ndatos:`;

const TEMPLATES: Readonly<Partial<Record<InsertId, { info: string; text: string }>>> = {
  bars: { info: 'grafica', text: chart('barras') },
  hbars: { info: 'grafica', text: chart('horizontal') },
  lines: { info: 'grafica', text: chart('lineas') },
  ring: { info: 'grafica', text: chart('anillo') },
  figure: { info: 'grafica', text: 'tipo: cifra\nvalor: \ntexto: ' },
  diagram: { info: 'mermaid', text: 'flowchart LR\n' },
  form: { info: 'ficha', text: '' },
};

/** What a block of this kind says before the author fills it in; null for one that is no drawn block. */
export function drawnTemplate(id: InsertId): { info: string; text: string } | null {
  return TEMPLATES[id] ?? null;
}

/** A view of the roots of a type, in one of its forms. The file names the type with the word the author reads. */
export function rootsView(kind: string, form: string): { info: string; text: string } {
  return { info: 'vista', text: `raices: ${kind.toLocaleLowerCase('es')}\nforma: ${form}` };
}
