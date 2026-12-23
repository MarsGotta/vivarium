import { useWindowDimensions } from 'react-native';

import { shellFor } from '../../model/layout';
import { BranchesPage, PhoneBranches } from '../../screens/Branches';
import { Detail } from '../../shell/wide';
import { View } from 'react-native';

export default function Ramas() {
  const { width } = useWindowDimensions();
  if (shellFor(width) === 'tabs') return <PhoneBranches />;
  // No part is open yet: the detail is the paper, as the board's writing page is, with its empty bar and the part she follows.
  return (
    <Detail tone="paper" testID="branches">
      <View style={{ height: 50 }} />
      <BranchesPage />
    </Detail>
  );
}
