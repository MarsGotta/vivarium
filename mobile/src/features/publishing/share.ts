// «Compartir» (MovilLibre «Guardado»): iOS's own sheet, for one of the two files, which she picks by its name.
import { ActionSheetIOS, Share } from 'react-native';
import { bookCopy } from '@ui/copy/book';
import type { BookReceipt } from '@engine/bindings';

import { fileUri } from '../../platform/file-names';
import { gaveUp } from '../../platform/record';

export function shareFiles(receipt: BookReceipt): void {
  const { folder, files } = receipt;
  if (!folder || !files.length) return;
  const send = (name: string) => void Share.share({ url: fileUri(`${folder}/${name}`) }).catch(() => gaveUp('book-share'));
  const [only, more] = files;
  if (only && !more) return send(only);
  ActionSheetIOS.showActionSheetWithOptions({ options: [...files, bookCopy.cancel], cancelButtonIndex: files.length }, (index) => {
    const name = files[index];
    if (name) send(name);
  });
}
