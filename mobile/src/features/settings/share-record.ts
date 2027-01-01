// «Compartir el registro de errores»: one text file with every line kept, through iOS's own sheet.
import { Share } from 'react-native';

import { unexpected } from '@ui/engine/trouble';
import { fileUri } from '../../platform/file-names';
import { noteTrouble } from '../../platform/record';

export function shareRecord(): void {
  // Asked for on the press: the screen is drawn without the engine or the device's folders.
  const bridge = require('vivarium-bridge') as typeof import('vivarium-bridge');
  const { prepareDeviceFolder } = require('../../space/space') as typeof import('../../space/space');
  const file = bridge.recordCopy(prepareDeviceFolder());
  if (file) void Share.share({ url: fileUri(file) }).catch((error: unknown) => noteTrouble(unexpected('promise', error)));
}
