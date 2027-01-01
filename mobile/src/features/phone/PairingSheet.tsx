// The sheet that connects the phone with the Mac: the camera reads the QR code the Mac shows, and the pairing runs through the
// Rust channel. The camera is asked for only here, and nothing it sees is kept.
import { CameraView, useCameraPermissions } from 'expo-camera';
import { useRef, useState } from 'react';
import { Text, View } from 'react-native';
import { es } from '@ui/copy/es';

import { useHub } from './hub-context';
import { hub as words } from '../../copy/copy';
import type { PairProblem } from './link';
import { usePalette, withAlpha } from '../../theme/palette';
import { Btn } from '../../ui/kit';
import { AppModal } from '../../ui/modal';
import { AnswerWait } from '../../ui/waits';
import { useInsets } from '../../ui/insets';

type Step = { readonly kind: 'scan' } | { readonly kind: 'working'; readonly code?: string } | { readonly kind: 'failed'; readonly problem: PairProblem };

/** What the phone says while the author answers on the Mac: the same six digits the Mac shows. */
export function Waiting({ code }: { code?: string }) {
  const p = usePalette();
  return (
    <View testID="pairing-working" style={{ marginTop: 10, marginBottom: 12, alignItems: 'center', gap: 8 }}>
      {/* «Cancelar» is always under it: that is how it is stopped. */}
      <AnswerWait centred who={es.waits.mac} title={code ? words.confirmOnMac : words.working} beat={code} testID="pairing-wait" />
      {code ? (
        <>
          <Text testID="pairing-code" style={{ fontSize: 40, lineHeight: 48, letterSpacing: 6, color: p.ink }}>
            {code}
          </Text>
          <Text style={{ fontSize: 13, lineHeight: 18, textAlign: 'center', color: p.ink3 }}>{words.sameCode}</Text>
        </>
      ) : null}
    </View>
  );
}

export function PairingSheet({ visible, onClose }: { visible: boolean; onClose: () => void }) {
  const p = usePalette();
  const insets = useInsets();
  const { pair } = useHub();
  const [permission, askPermission] = useCameraPermissions();
  const [step, setStep] = useState<Step>({ kind: 'scan' });
  const reading = useRef(false);

  const found = async (text: string) => {
    if (reading.current) return;
    reading.current = true;
    setStep({ kind: 'working' });
    const result = await pair(text, (code) => setStep({ kind: 'working', code }));
    if (result.ok) {
      reading.current = false;
      setStep({ kind: 'scan' });
      onClose();
      return;
    }
    setStep({ kind: 'failed', problem: result.problem });
  };

  const again = () => {
    reading.current = false;
    setStep({ kind: 'scan' });
  };

  const close = () => {
    again();
    onClose();
  };

  return (
    <AppModal visible={visible} transparent animationType="slide" onRequestClose={close}>
      <View style={{ flex: 1, justifyContent: 'flex-end', backgroundColor: withAlpha(p.shadowRgb, 0.28) }}>
        <View
          testID="pairing-sheet"
          style={{ backgroundColor: p.window, borderTopLeftRadius: 14, borderTopRightRadius: 14, paddingBottom: Math.max(insets.bottom, 16), paddingHorizontal: 20 }}
        >
          <View style={{ alignSelf: 'center', width: 36, height: 5, marginTop: 6, borderRadius: 3, backgroundColor: p.line2 }} />
          <Text accessibilityRole="header" style={{ marginTop: 18, fontSize: 17, fontWeight: '600', textAlign: 'center', color: p.ink }}>
            {words.scanTitle}
          </Text>
          {step.kind === 'failed' ? (
            <>
              <Text testID="pairing-problem" style={{ marginTop: 10, fontSize: 15, lineHeight: 21, textAlign: 'center', color: p.ink2 }}>
                {words.problems[step.problem]}
              </Text>
              <Btn wide label={words.retry} onPress={again} style={{ marginTop: 20 }} testID="pairing-retry" />
            </>
          ) : step.kind === 'working' ? (
            <Waiting code={step.code} />
          ) : permission?.granted ? (
            <>
              <Text style={{ marginTop: 10, fontSize: 15, lineHeight: 21, textAlign: 'center', color: p.ink2 }}>{words.scanText}</Text>
              <View style={{ marginTop: 16, height: 280, borderRadius: 12, overflow: 'hidden', backgroundColor: p.sunk }}>
                <CameraView
                  style={{ flex: 1 }}
                  facing="back"
                  barcodeScannerSettings={{ barcodeTypes: ['qr'] }}
                  onBarcodeScanned={({ data }) => void found(data)}
                />
              </View>
            </>
          ) : (
            <>
              <Text style={{ marginTop: 10, fontSize: 15, lineHeight: 21, textAlign: 'center', color: p.ink2 }}>
                {permission && !permission.canAskAgain ? words.camera.denied : words.scanText}
              </Text>
              {permission?.canAskAgain !== false ? <Btn wide label={words.camera.allow} onPress={() => void askPermission()} style={{ marginTop: 20 }} testID="pairing-allow" /> : null}
            </>
          )}
          <Btn wide variant="quiet" label={step.kind === 'failed' ? words.close : words.cancel} onPress={close} style={{ marginTop: 8 }} testID="pairing-close" />
        </View>
      </View>
    </AppModal>
  );
}
