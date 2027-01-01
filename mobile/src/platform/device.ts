// What the app asks of the device with what iOS brings (`modules/vivarium-device`): the words of a PDF, an interview recorded and
// written on it, and the clipboard. A build without the module answers null, and the screens say what they could not do.

export interface Heard {
  readonly second: number;
  readonly text: string;
}

export interface DeviceModule {
  copy(words: string): void;
  pdfPages(path: string): Promise<string[] | null>;
  askMicrophone(): Promise<boolean>;
  askSpeech(): Promise<boolean>;
  start(path: string): Promise<void>;
  pause(): void;
  resume(): boolean;
  status(): { seconds: number; level: number; recording: boolean } | null;
  stop(): void;
  pack(source: string, target: string): Promise<void>;
  transcribe(path: string, language: string): Promise<Heard[] | null>;
}

// A screenshot launch may stand a made-up device in its place; a normal build holds none of it.
const planted: () => DeviceModule | null =
  process.env.EXPO_PUBLIC_E2E === '1' ? () => (require('../e2e/states') as typeof import('../e2e/states')).plantedDevice() : () => null;

export const deviceModule = (): DeviceModule | null =>
  planted() ?? ((require('expo') as typeof import('expo')).requireOptionalNativeModule<DeviceModule & object>('VivariumDevice') as DeviceModule | null);
