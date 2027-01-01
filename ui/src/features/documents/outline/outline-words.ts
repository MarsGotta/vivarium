import type { OutlineRow, OutlineSection } from '../../../engine/bindings';
import { statusWithDay } from '../../../rules/documents/outline';

/** «publicada · vie 11 dic» for a row. */
export function rowStatusText(row: OutlineRow): string | null {
  return statusWithDay(row.status, row.level, row.day);
}

/** The same for a section. */
export function sectionStatusText(section: OutlineSection): string | null {
  return statusWithDay(section.status, section.level, section.day);
}
