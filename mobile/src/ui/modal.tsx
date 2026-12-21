// The app's one modal. iOS aborts an app that presents a modal in an orientation the modal does not list, and React Native's `Modal`
// lists only portrait unless told otherwise: on the iPad, which turns, every sheet, menu and full-screen page goes through this one.
import { Modal, type ModalProps } from 'react-native';

/** Every orientation the app's window may take; iOS keeps only those Info.plist allows for the device. */
export const ORIENTATIONS: NonNullable<ModalProps['supportedOrientations']> = ['portrait', 'portrait-upside-down', 'landscape', 'landscape-left', 'landscape-right'];

/** React Native's `Modal`, shown in whatever orientation the window is in. */
export function AppModal(props: Omit<ModalProps, 'supportedOrientations'>) {
  return <Modal {...props} supportedOrientations={ORIENTATIONS} />;
}
