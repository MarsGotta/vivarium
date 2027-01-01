// The page sheet the Escaleta's forms rise on: a title, «Cerrar» and what the form holds.
import { type ReactNode } from 'react';
import { KeyboardAvoidingView, Platform, ScrollView, Text, View } from 'react-native';

import { settingsCopy } from '../../../copy/settings-copy';
import { usePalette } from '../../../theme/palette';
import { Btn } from '../../../ui/kit';
import { AppModal } from '../../../ui/modal';

export function Sheet({ title, testID, onClose, children }: { title: string; testID: string; onClose: () => void; children: ReactNode }) {
  const p = usePalette();
  return (
    <AppModal visible animationType="slide" presentationStyle="pageSheet" onRequestClose={onClose}>
      <KeyboardAvoidingView behavior={Platform.OS === 'ios' ? 'padding' : undefined} testID={testID} style={{ flex: 1, backgroundColor: p.window }}>
        <View style={{ minHeight: 56, flexDirection: 'row', alignItems: 'center', paddingHorizontal: 16 }}>
          <Text accessibilityRole="header" style={{ flex: 1, fontSize: 17, fontWeight: '600', color: p.ink }}>
            {title}
          </Text>
          <Btn small variant="quiet" label={settingsCopy.close} onPress={onClose} testID={`${testID}-close`} />
        </View>
        <ScrollView keyboardShouldPersistTaps="handled" contentContainerStyle={{ paddingHorizontal: 16, paddingBottom: 32 }}>
          {children}
        </ScrollView>
      </KeyboardAvoidingView>
    </AppModal>
  );
}
