import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiOption, KiSelect } from '@kimen/angular';
import { es } from '../../../copy/es';

/** The two fields an old note can be filtered by: who it is about and until when it holds. A select shows only with something to choose. */
@Component({
  selector: 'vv-knowledge-filters',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiOption, KiSelect],
  template: `
    @if (people().length > 1) {
      <ki-select class="notes-filter" size="sm" [label]="copy.notesWho" [value]="person()" (change)="chosenPerson.emit(read($event))">
        <ki-option value="">{{ copy.notesAll }}</ki-option>
        @for (who of people(); track who) {
          <ki-option [value]="who">{{ who }}</ki-option>
        }
      </ki-select>
    }
    @if (untils().length > 1) {
      <ki-select class="notes-filter" size="sm" [label]="copy.notesUntil" [value]="until()" (change)="chosenUntil.emit(read($event))">
        <ki-option value="">{{ copy.notesAll }}</ki-option>
        @for (when of untils(); track when) {
          <ki-option [value]="when">{{ when }}</ki-option>
        }
      </ki-select>
    }
  `,
  styles: `
    :host { display: flex; flex-wrap: wrap; gap: 12px; }
    .notes-filter { flex: 0 1 240px; min-width: 0; }
  `,
})
export class KnowledgeFilters {
  readonly people = input.required<readonly string[]>();
  readonly untils = input.required<readonly string[]>();
  readonly person = input.required<string>();
  readonly until = input.required<string>();
  readonly chosenPerson = output<string>();
  readonly chosenUntil = output<string>();
  protected readonly copy = es.whoKnows;

  protected read(event: Event): string {
    return (event.currentTarget as HTMLSelectElement).value;
  }
}
