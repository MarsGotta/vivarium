// The detail of one thing: a sheet on the iPhone, the column at the right on the iPad.
import { type ReactNode } from 'react';
import { KeyboardAvoidingView, ScrollView, Text, View, useWindowDimensions } from 'react-native';

import { touched } from '../model/copy';
import { PANEL, shellFor } from '../model/layout';
import { usePanelPlacement } from '../shell/side';
import { usePalette, withAlpha } from '../theme/palette';
import { OnGround } from './field';
import { IconButton } from './kit';
import { Sheet, SheetHead } from './sheet';

interface Props {
  readonly title: string;
  readonly meta?: string;
  readonly close: { readonly label: string; readonly onPress: () => void };
  readonly testID: string;
  readonly children: ReactNode;
  /** White cards of rows stand on it, so its own ground is the window's. */
  readonly grouped?: boolean;
  /** The step of the sheet she came from. */
  readonly back?: () => void;
}

export function Panel({ title, meta, close, testID, children, grouped, back }: Props) {
  const p = usePalette();
  const { width } = useWindowDimensions();
  const over = usePanelPlacement() === 'over';
  const head = (
    <View style={{ flexDirection: 'row', alignItems: 'flex-start', gap: 8 }}>
      {back ? <IconButton name="chevron-left" label={touched.back} onPress={back} testID={`${testID}-back`} /> : null}
      <View style={{ flex: 1 }}>
        <Text accessibilityRole="header" style={{ fontSize: 17, fontWeight: '600', color: p.ink }}>
          {title}
        </Text>
        {meta ? <Text style={{ marginTop: 2, fontSize: 13, lineHeight: 18, color: p.ink3 }}>{meta}</Text> : null}
      </View>
      <IconButton name="x" label={close.label} onPress={close.onPress} testID={`${testID}-close`} />
    </View>
  );
  if (shellFor(width) === 'tabs') {
    return (
      <Sheet testID={testID} onClose={close.onPress} window={grouped}>
        <OnGround.Provider value={grouped ?? false}>
          <SheetHead title={title} onClose={close.onPress} back={back} testID={testID} close={{ label: close.label, testID: `${testID}-close` }} />
          {meta ? <Text style={{ marginHorizontal: 4, fontSize: 13, lineHeight: 18, color: p.ink3 }}>{meta}</Text> : null}
          {children}
        </OnGround.Provider>
      </Sheet>
    );
  }
  return (
    // Over the page's right edge, under its bar, when beside it the page would have no room for its words (an iPad held upright).
    <KeyboardAvoidingView
      behavior="padding"
      testID={testID}
      style={{ width: PANEL, borderLeftWidth: 1, borderLeftColor: p.line, backgroundColor: grouped ? p.window : p.raised, ...(over ? { position: 'absolute', top: 0, right: 0, bottom: 0, boxShadow: `-12px 0 32px -16px ${withAlpha(p.shadowRgb, 0.3)}` } : {}) }}
    >
      <ScrollView keyboardShouldPersistTaps="handled" contentContainerStyle={{ padding: 16 }}>
        <OnGround.Provider value={grouped ?? false}>
          {head}
          {children}
        </OnGround.Provider>
      </ScrollView>
    </KeyboardAvoidingView>
  );
}
