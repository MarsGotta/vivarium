// The pages of Raíces read the author's folder while they draw, and a long work takes its time. What they have for certain (the bar, the way
// back, the title) and the shape of the rest are drawn first, and the page takes their place once it has read.
import { router } from 'expo-router';
import { type ReactNode } from 'react';
import { View, useWindowDimensions } from 'react-native';

import { EachWork } from '../../space/each-work';
import { tabs } from '../../copy/copy';
import { shellFor } from '../../platform/layout';
import { WideBar } from '../../shell/bar';
import { NavBar, PhoneBody, PhoneScreen } from '../../ui/phone';
import { Detail } from '../../ui/wide';
import { BarTitle } from '../../ui/roots-kit';
import { AfterPaint } from '../../ui/skeletons';

interface Props {
  /** The page's own, so that whoever looks for it finds it from the first frame. */
  readonly testID: string;
  /** Left out where only the reading says it: the name of a root. */
  readonly title?: string;
  readonly paper?: boolean;
  /** Where the way back says it goes: Raíces, unless the page is one of the Árbol's. */
  readonly from?: string;
  readonly gaps: ReactNode;
}

function Frame({ testID, title = '', paper = false, from = tabs.raices, gaps }: Props) {
  const { width } = useWindowDimensions();
  if (shellFor(width) === 'sidebar') {
    return (
      <Detail tone={paper ? 'paper' : 'window'} testID={testID}>
        <WideBar title={title} />
        <View style={{ paddingHorizontal: 28, maxWidth: 760 }}>{gaps}</View>
      </Detail>
    );
  }
  return (
    <PhoneScreen testID={testID} paper={paper}>
      <NavBar back={{ label: from, onPress: () => router.back() }} title={title ? <BarTitle>{title}</BarTitle> : undefined} />
      <PhoneBody>{gaps}</PhoneBody>
    </PhoneScreen>
  );
}

export function ReadFrame({ children, ...frame }: Props & { children: ReactNode }) {
  return (
    <EachWork>
      <AfterPaint gaps={<Frame {...frame} />}>{children}</AfterPaint>
    </EachWork>
  );
}
