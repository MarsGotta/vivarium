import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es } from '../../../copy/es';
import { plannedName, shortPlanned } from '../../../rules/publishing/planned';
import { isIsoDate } from '../../../rules/dates';
import { PublicationStore } from '../../../state/publishing/publication.store';
import { EditorSessionStore } from '../../../state/writing/editor-session.store';
import { Waits } from '../../../shared/waits';
import { DateField } from '../../../shared/date-field';
import { FieldPopover, FieldState } from '../../../shared/field-popover';

/**
 * The planned delivery date of the open branch, in its header, and the popover that sets it: as
 * Main.dc.html draws the control and EstadosOficio.dc.html the popover. It is shown, never counted.
 */
@Component({
  selector: 'vv-planned-date',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [DateField, FieldPopover, KiButton, KiIcon, Waits],
  templateUrl: './planned-date.html',
  styleUrl: './planned-date.css',
})
export class PlannedDate {
  private readonly publication = inject(PublicationStore);
  private readonly session = inject(EditorSessionStore);
  protected readonly copy = es.planned;
  protected readonly state = new FieldState(() => this.session.current()?.id);
  protected readonly text = signal('');
  protected readonly planned = computed(() => this.session.current()?.planned ?? null);
  protected readonly words = computed(() => {
    const date = this.planned();
    return date ? shortPlanned(date) : this.copy.none;
  });
  /** A published part has no planned day: the line under its title says the day it came out instead. */
  protected readonly published = computed(() => this.session.current()?.status === 'published');
  protected readonly name = computed(() => plannedName(this.planned()));
  protected readonly valid = computed(() => isIsoDate(this.text()));

  protected toggle(): void {
    if (this.state.open()) {
      this.state.close();
      return;
    }
    this.text.set(this.planned() ?? '');
    this.state.show();
  }

  protected async save(): Promise<void> {
    if (this.valid()) await this.write(this.text());
  }

  protected async clear(): Promise<void> {
    await this.write(null);
  }

  private async write(date: string | null): Promise<void> {
    await this.state.write(() => this.publication.setPlanned(date));
  }
}
