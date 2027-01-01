// The words of the open work, kept in a signal: a template that says one of them is drawn again when the open work, or what it calls
// its levels, changes. Imported once, before the app starts.
import { signal } from '@angular/core';
import { keepWordsIn } from '../../copy/words';

keepWordsIn((first) => {
  const words = signal(first);
  return { get: () => words(), set: (next) => words.set(next) };
});
