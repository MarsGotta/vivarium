// LibreCrono: the dated events of a work. The months its roots say are a shared rule, tested in `tests/whole/journeys`.
import { datedEvents } from '../src/features/story/chronology-model';

test('E162 · dated events keep their order, soft when «about», and their mark is written where it changes', () => {
  const event = (id: string, year: string, soft = false) => ({ root: { id, name: id }, soft, marks: { years: year } });
  const drawn = datedEvents({ scale: 'years', events: [event('dock', '1789'), event('flood', '1920', true), event('fair', '1920'), { root: { id: 'song', name: 'song' }, marks: null }] } as never);
  expect(drawn.map((one) => [one.name, one.mark, one.soft])).toEqual([['dock', '1789', false], ['flood', '1920', true], ['fair', '', false]]);
});
