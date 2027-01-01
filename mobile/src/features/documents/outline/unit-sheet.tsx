// A part of the Escaleta, pressed on the iPhone (`iPhoneEscaletaDetalle`): what happens in it, edited here, who narrates it, where it
// stands, and «Abrir», the only thing that leaves the Escaleta.
import { useState } from 'react';
import { KeyboardAvoidingView, Platform, Pressable, ScrollView, Text, View } from 'react-native';
import type { OutlineStation, OutlineUnit, OutlineView } from '@engine/bindings';
import { es } from '@ui/copy/es';
import { lineText } from '@ui/rules/documents/outline-edit';
import { unitFoot } from '@ui/rules/documents/outline-views';

import { review } from '../../../copy/copy';
import { outlineCopy } from '../../../copy/outline-copy';
import { openUnitLabel, stationName } from './outline';
import { usePalette, withAlpha } from '../../../theme/palette';
import { useInsets } from '../../../ui/insets';
import { Btn, IconButton, prose } from '../../../ui/kit';
import { AppModal } from '../../../ui/modal';
import { FoundLines } from './found';
import { NarratorChoice, SummaryEditor } from './parts';

export interface UnitSheetProps {
  readonly view: OutlineView;
  readonly unit: OutlineUnit;
  readonly station: OutlineStation;
  readonly at: number;
  /** Whether the summary opens being written, as it does for a part just added. */
  readonly writing?: boolean;
  /** Whether somebody tells the work's texts: nobody is asked for otherwise. */
  readonly told: boolean;
  readonly onSummary: (text: string) => void;
  readonly onNarrator: (name: string) => void;
  readonly onOpen: () => void;
  readonly onClose: () => void;
}

function Fact({ name, children }: { name: string; children: React.ReactNode }) {
  const p = usePalette();
  return (
    <View style={{ flexDirection: 'row', alignItems: 'center', gap: 16, minHeight: 44, paddingVertical: 6, borderTopWidth: 1, borderTopColor: p.line }}>
      <Text style={{ fontSize: 15, color: p.ink3 }}>{name}</Text>
      <View style={{ flex: 1, alignItems: 'flex-end' }}>{children}</View>
    </View>
  );
}

export function UnitSheet({ view, unit, station, at, writing: asked, told, onSummary, onNarrator, onOpen, onClose }: UnitSheetProps) {
  const p = usePalette();
  const insets = useInsets();
  const [writing, setWriting] = useState(asked ?? false);
  const said = lineText(unit);
  return (
    <AppModal visible transparent animationType="slide" onRequestClose={onClose}>
      <Pressable accessibilityLabel={review.close} onPress={onClose} style={{ position: 'absolute', top: 0, left: 0, right: 0, bottom: 0, backgroundColor: withAlpha(p.scrimRgb, 0.28) }} />
      <KeyboardAvoidingView behavior={Platform.OS === 'ios' ? 'padding' : undefined} pointerEvents="box-none" style={{ flex: 1, justifyContent: 'flex-end' }}>
        <View testID="unit-sheet" style={{ maxHeight: '82%', minHeight: 420, backgroundColor: p.window, borderTopLeftRadius: 14, borderTopRightRadius: 14 }}>
          <View style={{ alignSelf: 'center', width: 36, height: 5, marginTop: 6, borderRadius: 3, backgroundColor: p.line2 }} />
          <ScrollView keyboardShouldPersistTaps="handled" contentContainerStyle={{ paddingHorizontal: 20, paddingTop: 10, paddingBottom: Math.max(insets.bottom, 16) + 8 }}>
            <View style={{ flexDirection: 'row', alignItems: 'flex-start' }}>
              <View style={{ flex: 1 }}>
                <Text style={{ fontSize: 13, color: p.ink3 }}>{stationName(station, at)}</Text>
                <Text accessibilityRole="header" style={{ marginTop: 2, fontSize: 19, lineHeight: 26, fontWeight: '600', color: p.ink }}>
                  {unit.narrator && !unit.eve ? `${unit.title} · ${unit.narrator}` : unit.title}
                </Text>
              </View>
              <IconButton name="x" label={review.close} onPress={onClose} testID="unit-close" />
            </View>
            <View style={{ marginTop: 12, marginBottom: 14 }}>
              {writing ? (
                <SummaryEditor unit={unit} size={17} onSave={onSummary} onDone={() => setWriting(false)} />
              ) : (
                <Pressable testID="unit-summary" accessibilityRole="button" accessibilityLabel={es.outlineViews.editSummary.replace('{unit}', unit.title)} onPress={() => setWriting(true)}>
                  <Text style={[prose(false), { fontSize: 17, lineHeight: 26, color: said ? p.ink : p.ink3 }]}>{said || es.outlineViews.summaryPlaceholder}</Text>
                </Pressable>
              )}
            </View>
            <View style={{ marginBottom: 10 }}>
              <FoundLines branch={unit.id} size={15} />
            </View>
            {told ? (
              <Fact name={outlineCopy.narrates}>
                <NarratorChoice view={view} unit={unit} onPick={onNarrator} />
              </Fact>
            ) : null}
            <Fact name={outlineCopy.stands}>
              <Text style={{ fontSize: 15, color: p.ink }}>{unitFoot(unit, view)}</Text>
            </Fact>
            <View style={{ marginTop: 14, gap: 6 }}>
              {writing ? null : <Btn wide variant="secondary" label={outlineCopy.changeSummary} onPress={() => setWriting(true)} testID="unit-edit" />}
              <Btn wide variant="quiet" label={openUnitLabel(unit, view)} onPress={onOpen} testID="unit-open" />
            </View>
          </ScrollView>
        </View>
      </KeyboardAvoidingView>
    </AppModal>
  );
}
