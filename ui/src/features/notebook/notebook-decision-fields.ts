import { ChangeDetectionStrategy, Component, computed, effect, input, model, output, signal, untracked } from '@angular/core';
import { KiButton, KiOption, KiSelect } from '@kimen/angular';
import { es } from '../../copy/es';

/** The states a decision the author keeps can be in: the engine reads «retirada» as no longer watched. */
const STATES = ['decidida', 'retirada'] as const;

/** The fields a decision may leave empty: they are added when the author wants them. */
type Optional = 'now' | 'replaces' | 'decidedBy';

/**
 * What only a decision says: its state (the stored one, with the computed one as a note under it), and what holds now,
 * what it replaced and who decided it, which stay under «Añadir un campo» while they are empty.
 */
@Component({
  selector: 'vv-notebook-decision-fields',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiOption, KiSelect],
  template: `
    <dt>{{ copy.state }}</dt>
    <dd>
      <ki-select [label]="copy.state" size="sm" [value]="state()" (change)="state.set(read($event))">
        <ki-option value="">{{ copy.stateUnset }}</ki-option>
        @for (option of states; track option) {
          <ki-option [value]="option">{{ option === 'retirada' ? copy.retired : copy.decided }}</ki-option>
        }
      </ki-select>
      @if (pending()) {
        <p class="note vv-meta" data-pending-note>{{ copy.stillTold }} · <button type="button" class="link" (click)="goTo.emit()">{{ goText() }}</button></p>
      }
    </dd>
    @if (shown('now')) {
      <dt>{{ copy.now }}</dt>
      <dd><textarea rows="1" [attr.aria-label]="copy.now" [value]="now()" (input)="now.set(read($event))" spellcheck="false" autocorrect="off" autocapitalize="off"></textarea></dd>
    }
    @if (shown('replaces')) {
      <dt>{{ copy.replaces }}</dt>
      <dd><textarea rows="1" [attr.aria-label]="copy.replaces" [value]="replaces()" (input)="replaces.set(read($event))" spellcheck="false" autocorrect="off" autocapitalize="off"></textarea></dd>
    }
    @if (shown('decidedBy')) {
      <dt>{{ copy.decidedBy }}</dt>
      <dd><input [attr.aria-label]="copy.decidedBy" [value]="decidedBy()" (input)="decidedBy.set(read($event))" spellcheck="false" autocorrect="off" autocapitalize="off" /></dd>
    }
    @if (missing().length) {
      <dt>{{ copy.addField }}</dt>
      <dd class="add">
        @for (field of missing(); track field.id) {
          <ki-button variant="quaternary" size="sm" (click)="add(field.id)">{{ field.label }}</ki-button>
        }
      </dd>
    }
  `,
  styleUrl: './notebook-fields.css',
})
export class NotebookDecisionFields {
  readonly state = model('');
  readonly now = model('');
  readonly replaces = model('');
  readonly decidedBy = model('');
  /** Whether the work still tells what the decision replaced: the note under the state says so. */
  readonly pending = input(false);
  readonly goText = input('');
  readonly goTo = output<void>();
  protected readonly copy = es.notebook.entry;
  protected readonly states = STATES;
  private readonly added = signal<readonly Optional[]>([]);
  private readonly fields = computed(() => [
    { id: 'now' as const, label: this.copy.now, value: this.now() },
    { id: 'replaces' as const, label: this.copy.replaces, value: this.replaces() },
    { id: 'decidedBy' as const, label: this.copy.decidedBy, value: this.decidedBy() },
  ]);
  /** The fields that have no words yet and were not asked for. */
  protected readonly missing = computed(() => this.fields().filter((field) => !field.value && !this.added().includes(field.id)));

  constructor() {
    // A field that has words stays in view, even while the author empties it to write it again.
    effect(() => {
      const filled = this.fields().filter((field) => field.value).map((field) => field.id);
      untracked(() => this.added.update((list) => (filled.every((id) => list.includes(id)) ? list : [...new Set([...list, ...filled])])));
    });
  }

  protected shown(id: Optional): boolean {
    return this.added().includes(id);
  }

  protected add(id: Optional): void {
    this.added.update((list) => [...list, id]);
  }

  protected read(event: Event): string {
    return (event.currentTarget as HTMLInputElement).value;
  }
}
