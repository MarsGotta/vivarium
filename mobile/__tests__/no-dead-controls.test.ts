// A screen shows only what works: a button, or a row with a chevron, that is drawn has something to do. This reads the screens'
// sources; what an action depends on at run time (`onPress={ready ? send : undefined}`) is the screens' own tests' to show.
import { readFileSync, readdirSync } from 'node:fs';
import { join, relative } from 'node:path';
import ts from 'typescript';

const BUTTONS = ['Pressable', 'Btn', 'IconButton', 'BarButton', 'WaitButton', 'WaitIcon'];
const ROWS = ['Row', 'SideRow', 'Card'];

/** Drawn disabled on purpose, each by a decision or a board. */
const DRAWN_ON_PURPOSE = [
  'screens/OutlineDocument.tsx: IconButton disabled', // «Episodio»: mobile-plan, «The links»
  'screens/Write.tsx: IconButton disabled', // the writing bar's «Más»
  'screens/bring-in-parts.tsx: WaitButton disabled', // `iPhoneTraerArbol`: what needs the Mac while it is away
];

const src = join(__dirname, '../src');
const files = (folder: string): string[] =>
  readdirSync(folder, { withFileTypes: true }).flatMap((entry) =>
    entry.isDirectory() ? files(join(folder, entry.name)) : entry.name.endsWith('.tsx') ? [join(folder, entry.name)] : [],
  );

/** What is wrong with one element, or nothing. */
function dead(tag: string, attributes: ts.JsxAttributes): string | null {
  const named = new Map(
    attributes.properties.filter(ts.isJsxAttribute).map((attribute) => [attribute.name.getText(), attribute.initializer?.getText() ?? 'true'] as const),
  );
  const spread = attributes.properties.some(ts.isJsxSpreadAttribute);
  const acts = spread || named.has('onPress') || named.has('work');
  if (BUTTONS.includes(tag)) {
    if (named.get('disabled') === 'true') return `${tag} disabled`;
    return acts || named.get('accessible') === '{false}' ? null : `${tag} with no onPress`;
  }
  return ROWS.includes(tag) && named.has('chevron') && !acts ? `${tag} with a chevron and no onPress` : null;
}

function deadIn(file: string): string[] {
  const found: string[] = [];
  const visit = (node: ts.Node): void => {
    if (ts.isJsxOpeningElement(node) || ts.isJsxSelfClosingElement(node)) {
      const what = dead(node.tagName.getText(), node.attributes);
      if (what) found.push(`${relative(src, file)}: ${what}`);
    }
    ts.forEachChild(node, visit);
  };
  visit(ts.createSourceFile(file, readFileSync(file, 'utf8'), ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX));
  return found;
}

test('no screen draws a button, or a row with a chevron, that does nothing', () => {
  expect(files(src).flatMap(deadIn).filter((found) => !DRAWN_ON_PURPOSE.includes(found))).toEqual([]);
});
