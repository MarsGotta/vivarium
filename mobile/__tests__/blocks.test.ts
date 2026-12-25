// What «Insertar» offers (P20) and how «Quién sabe qué» is told on a narrow screen (P22, E28), over the desktop's own rules.
import type { KnowsCell, WhoKnows } from '../../ui/src/engine/bindings';
import { isScreenBlock, phoneMenu, PHONE_WITHOUT, type PhoneInsert } from '../src/model/insert';
import { knowsCards } from '../src/model/who-knows';

const part: PhoneInsert = { group: 'Para la historia', leaf: { noun: 'parte', gender: 'feminine' }, scenes: true, draft: true, connected: true };
const ids = (at: PhoneInsert, query = '') => phoneMenu(query, at).sections.flatMap((section) => section.rows.map((row) => row.id));

describe('«Insertar»', () => {
  it('opens with the group of the kit, in its words, and then the text blocks', () => {
    const menu = phoneMenu('', part);
    expect(menu.sections.map((section) => section.title)).toEqual(['Para la historia', 'Texto', 'Imagen y archivos', 'Con ayuda']);
    expect(ids(part).slice(0, 4)).toEqual(['scene', 'mention', 'root', 'part']);
  });

  it('offers nothing the phone has no way to put in', () => {
    expect(ids(part).filter((id) => (PHONE_WITHOUT as readonly string[]).includes(id))).toEqual([]);
    expect(ids(part, 'gráfica')).not.toContain('bars');
  });

  it('has a scene break in a kit with scenes and a separator in one without, never both', () => {
    expect(ids(part)).toContain('scene');
    expect(ids(part)).not.toContain('rule');
    expect(ids({ ...part, scenes: false })).toContain('rule');
    expect(ids({ ...part, scenes: false })).not.toContain('scene');
  });

  it('with no AI shows the blocks that need it, off, and says how to have them; the rest works', () => {
    const menu = phoneMenu('', { ...part, connected: false });
    const rows = menu.sections.flatMap((section) => section.rows);
    expect(rows.filter((row) => row.off).map((row) => row.id)).toEqual(['draft', 'ask']);
    expect(menu.needsAi).not.toBeNull();
  });

  it('finds a block by its name, and offers a root called what matches none', () => {
    expect(ids(part, 'tabla')).toContain('table');
    expect(ids(part, 'Telmo')).toEqual(['createRoot', 'leave']);
  });

  it('leaves to the screen what reaches past the text', () => {
    expect(['mention', 'root', 'part', 'comment'].map((id) => isScreenBlock(id as 'mention'))).toEqual([true, true, true, true]);
    expect(isScreenBlock('scene')).toBe(false);
  });
});

const cell = (who: string, state: KnowsCell['state'], since: string | null = null, draft = false): KnowsCell => ({ who, state, sinceId: since, since, draft, sentence: null, later: null });
const table: WhoKnows = {
  moments: [],
  moment: null,
  people: [{ id: 'nora', name: 'Nora Vance' }, { id: 'iris', name: 'Iris Calloway' }, { id: 'theo', name: 'Theo Marlow' }, { id: 'lena', name: 'Lena Ford' }],
  secrets: [{ id: 'cartas', name: 'Las cartas', summary: '', cells: [cell('nora', 'knows', '2 (I)'), cell('iris', 'unaware'), cell('theo', 'suspects', '8 (III)', true), cell('lena', 'unaware')] }],
  notes: [],
};

describe('E28: «Quién sabe qué»', () => {
  it('says who knows and since when, who only suspects it, and tells the rest together', () => {
    const [card] = knowsCards(table, 'secret', new Set());
    expect(card?.rows.map((row) => [row.name, row.says, row.mark])).toEqual([
      ['Nora', 'desde 2 (I)', 'knows'],
      ['Theo', 'lo sospecha · 8 (III) · borrador', 'suspects'],
      ['Iris y 1 más', 'no lo saben', 'unaware'],
    ]);
  });

  it('shows each of the rest once she opens that row', () => {
    const [card] = knowsCards(table, 'secret', new Set(['cartas']));
    expect(card?.rows.map((row) => row.name)).toEqual(['Nora', 'Theo', 'Iris', 'Lena']);
  });

  it('reads the same table by person', () => {
    const cards = knowsCards(table, 'person', new Set());
    expect(cards.map((card) => card.title)).toEqual(['Nora Vance', 'Iris Calloway', 'Theo Marlow', 'Lena Ford']);
    expect(cards[2]?.rows).toEqual([{ cross: { secret: 'cartas', who: 'theo' }, name: 'Las cartas', mark: 'suspects', says: 'lo sospecha · 8 (III) · borrador' }]);
  });
});
