import { fileURLToPath } from 'node:url';
import path from 'node:path';

/** The repository root: the copy whose app the gates judge. */
export const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../..');
export const FIXTURES = path.join(ROOT, 'fixtures');
export const CANVAS = path.join(ROOT, 'design', 'canvas');
export const CHAPTER_5 = 'tidewater/branches/ep3-harvest-festival/ch-05-iris';
export const PART_2 = `${CHAPTER_5}/part-2.md`;
