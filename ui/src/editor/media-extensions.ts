// The extensions of pictures, sounds, films, files and cards, as far as the screen that holds the editor can serve them.
import type { AnyExtension } from '@tiptap/core';
import { mediaUrl } from '../engine/media';
import { Cards } from './cards';
import type { DrawnBlockOptions } from './drawn-node';
import { MediaBlock } from './media-block';
import { MediaFiles, sayQuietly } from './media-files';
import { MediaWaiting } from './media-waiting';

/** What the screen says of the files of the text. */
export interface MediaOptions {
  /** A page that loads no file of the work (the phone's) still draws each one's place, with its name. */
  mediaBoxes?: boolean;
  /**
   * Pictures, sounds and films: the work the text is in (none for a document of the space), the document it is, whether the text
   * takes them, and how a file is copied in beside the document.
   */
  media?: {
    workId: () => string | null;
    owner: () => string | null;
    allowed: () => boolean;
    add: (name: string, bytes: Uint8Array) => Promise<string>;
    /** As `add`, for a file of any format, which is linked and never shown. */
    attach?: (name: string, bytes: Uint8Array) => Promise<string>;
  };
  /**
   * What draws the blocks Vivarium draws (P20): the fences, the cards of links and files and the galleries. Without it they stay
   * as words, as on the phone.
   */
  drawn?: { drawers: DrawnBlockOptions['drawers']; size: (workId: string | null, owner: string, path: string) => Promise<number> };
}

/** The block of a picture, sound or film, and the files that reach the text: where the text can say what its document is. */
export function mediaExtensions({ media, mediaBoxes, drawn }: MediaOptions): AnyExtension[] {
  if (!media) return mediaBoxes ? [MediaBlock] : [];
  const url = (path: string): string | null => {
    const owner = media.owner();
    return owner === null ? null : mediaUrl(media.workId(), owner, path);
  };
  const files = MediaFiles.configure({ allowed: media.allowed, add: media.add, attach: media.attach, say: sayQuietly, owner: media.owner });
  return [MediaBlock.configure({ url }), files, MediaWaiting, ...cardExtensions(drawn, media, url)];
}

/** The cards of links and files and the galleries, where the screen draws them. */
function cardExtensions(drawn: MediaOptions['drawn'], media: NonNullable<MediaOptions['media']>, url: (path: string) => string | null): AnyExtension[] {
  if (!drawn) return [];
  const size = (path: string): Promise<number> => {
    const owner = media.owner();
    return owner === null ? Promise.reject(new Error('no document')) : drawn.size(media.workId(), owner, path);
  };
  return [Cards.configure({ url, size })];
}
