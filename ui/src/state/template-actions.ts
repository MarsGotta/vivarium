import { Injectable, signal } from '@angular/core';

/**
 * What the name of the template above a root's title offers: editing it and changing to another. Each entry shows only once
 * the screen that does it has given its function here.
 */
@Injectable({ providedIn: 'root' })
export class TemplateActions {
  readonly edit = signal<((templateId: string) => void) | null>(null);
  readonly change = signal<((rootId: string) => void) | null>(null);
}
