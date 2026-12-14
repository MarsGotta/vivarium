import { Injectable, type TemplateRef, signal } from '@angular/core';

/**
 * What the map puts in the shell's right panel while something on it is chosen: the detail of a root or of a line, the words
 * for a new line, or what a root knows chapter by chapter. The map owns the template; the panel only shows it.
 */
@Injectable()
export class MapPanel {
  readonly detail = signal<TemplateRef<unknown> | null>(null);
}
