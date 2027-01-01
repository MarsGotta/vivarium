import { Redirect } from 'expo-router';
import { useState } from 'react';

import { useSpace } from '../space/space-context';
import { Welcome } from '../features/library/Welcome';

/** The welcome is for the first time. With a tree on this device the app opens where she writes, as «Empezar» does, and in the library
 * when her space could not be read, which says so. It is asked once a launch: the trees that arrive from her Mac while she reads the
 * welcome do not take it from her. */
export default function Index() {
  const { reading, failure } = useSpace();
  const [first] = useState(() => !failure && !reading?.works.length);
  if (first) return <Welcome />;
  return <Redirect href={failure ? '/biblioteca' : '/ramas'} />;
}
