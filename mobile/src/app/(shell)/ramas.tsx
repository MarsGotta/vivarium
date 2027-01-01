import { useWindowDimensions } from 'react-native';

import { shellFor } from '../../platform/layout';
import { BranchesPage, PhoneBranches } from '../../features/tree/Branches';
import { WideBar } from '../../shell/bar';
import { Detail } from '../../ui/wide';

export default function Ramas() {
  const { width } = useWindowDimensions();
  if (shellFor(width) === 'tabs') return <PhoneBranches />;
  // No part is open yet: the detail is the paper, as the board's writing page is, with the work's two views in its bar and the part she follows.
  return (
    <Detail tone="paper" testID="branches">
      <WideBar title="" />
      <BranchesPage />
    </Detail>
  );
}
