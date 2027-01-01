// What the page of a root calls a text of the work and its own root, by the rules the Mac and the phone share.
import { speak } from '@ui/copy/words';
import { shortNameOf, sinceLabel, wordsOfPart } from '@ui/rules/roots/root-page';


const level = (singular: string, gender: string) => ({ singular, plural: `${singular}s`, gender });

afterEach(() => speak(null, []));

it('E140 · a moment that is gone is called by the species’ last level', () => {
  speak({ narrative: true, shortTexts: false }, [level('Libro', 'masculine'), level('Víspera', 'feminine')]);
  expect(sinceLabel({ kind: 'gone' } as never)).toBe('Desde una víspera que ya no está');
  expect(wordsOfPart()).toEqual({ article: 'una', other: 'otra', noun: 'víspera' });
});

it('a root is called by the alias its name begins with, and otherwise by its whole name', () => {
  expect(shortNameOf('Nora Vance', ['Nora'])).toBe('Nora');
  expect(shortNameOf('Las cartas', ['cartas'])).toBe('Las cartas');
  expect(shortNameOf('Nora', ['Nora Vance'])).toBe('Nora');
  expect(shortNameOf('Noray', ['Nora'])).toBe('Noray');
});
