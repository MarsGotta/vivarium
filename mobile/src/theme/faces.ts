// The files of the Literata faces, by the name the app gives each (`vivarium-theme.ts`).
import { PROSE_FONT, PROSE_FONT_ITALIC, PROSE_FONT_MEDIUM, PROSE_FONT_MEDIUM_ITALIC, PROSE_FONT_SEMIBOLD, PROSE_FONT_TITLE } from './vivarium-theme';

export const PROSE_FACES = {
  [PROSE_FONT]: require('../../assets/fonts/Literata18_400Regular.ttf'),
  [PROSE_FONT_MEDIUM]: require('../../assets/fonts/Literata18_500Medium.ttf'),
  [PROSE_FONT_SEMIBOLD]: require('../../assets/fonts/Literata18_600SemiBold.ttf'),
  [PROSE_FONT_ITALIC]: require('../../assets/fonts/Literata18_400Regular_Italic.ttf'),
  [PROSE_FONT_MEDIUM_ITALIC]: require('../../assets/fonts/Literata18_500Medium_Italic.ttf'),
  [PROSE_FONT_TITLE]: require('../../assets/fonts/Literata30_500Medium.ttf'),
};
