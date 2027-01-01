import { ChangeDetectionStrategy, Component, ElementRef, Injector, ViewEncapsulation, afterNextRender, computed, inject, input, signal, viewChild } from '@angular/core';
import { KiMenu, KiMenuItem } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { OutlineUnit, OutlineView } from '../../../engine/bindings';
import { OutlineEditStore } from '../../../state/documents/outline-edit.store';

let serial = 0;

/**
 * Who narrates a unit, changed from the tag with the name (EscaletaEstados, «Cambiar quién narra»): the characters of the
 * work and «Otra persona…». It only changes the outline: a part that has text is not touched. Beside the names an open card
 * offers it is a chip, «Otra persona…», with everybody else.
 */
@Component({
  selector: 'vv-outline-narrator',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [KiMenu, KiMenuItem],
  template: `
    @if (writing()) {
      <input #field class="de-other" type="text" [attr.aria-label]="copy.otherPersonLabel" (keydown)="key($event, field.value)"
        (blur)="name(field.value)" (click)="$event.stopPropagation()" />
    } @else {
      @if (beside()) {
        <button type="button" class="vv-chip" [id]="id" aria-haspopup="menu">{{ copy.otherPerson }}</button>
      } @else {
        <button type="button" class="vv-pov de-who" [id]="id" [attr.data-h]="unit().tone ?? 0" [attr.aria-label]="label()" aria-haspopup="menu"
          (click)="$event.stopPropagation()">{{ unit().narrator ?? copy.narratorUnknown }}</button>
      }
      <ki-menu [anchor]="id" [label]="label()">
        @for (person of people(); track person.root) {
          <ki-menu-item type="checkbox" [value]="person.root" [checked]="person.name === unit().narrator" (click)="pick(person.name)">{{ person.name }}</ki-menu-item>
        }
        <ki-menu-item value="other" (click)="other()">{{ beside() ? copy.writeName : copy.otherPerson }}</ki-menu-item>
      </ki-menu>
    }
  `,
  styles: `
    vv-outline-narrator { display: block; min-width: 0; }
    vv-outline-narrator .de-who { border: 0; font-family: var(--vv-font-ui); cursor: default; max-width: 100%; overflow: hidden; }
    vv-outline-narrator .de-other { width: 100%; box-sizing: border-box; height: 22px; border: 1px solid var(--vv-moss); border-radius: 6px; padding: 0 6px; background: var(--vv-raised); color: var(--vv-ink); font-size: 11px; outline: 0; }
  `,
})
export class OutlineNarratorTag {
  readonly outline = input.required<OutlineView>();
  readonly unit = input.required<OutlineUnit>();
  /** The names already offered beside it, when it is the chip of an open card. */
  readonly beside = input<readonly string[] | null>(null);
  protected readonly copy = es.outlineViews;
  protected readonly people = computed(() => this.outline().people.filter((person) => !this.beside()?.includes(person.name)));
  private readonly edit = inject(OutlineEditStore);
  private readonly injector = inject(Injector);
  private readonly field = viewChild<ElementRef<HTMLInputElement>>('field');
  protected readonly id = `outline-who-${(serial += 1)}`;
  protected readonly writing = signal(false);
  protected readonly label = computed(() => fill(this.copy.narratorLabel, { unit: this.unit().title }));

  pick(name: string): void {
    if (name !== this.unit().narrator) void this.edit.change({ kind: 'narrator', branch: this.unit().id, name });
  }

  protected other(): void {
    this.writing.set(true);
    afterNextRender(() => this.field()?.nativeElement.focus(), { injector: this.injector });
  }

  protected key(event: KeyboardEvent, value: string): void {
    event.stopPropagation();
    if (event.key === 'Escape') this.writing.set(false);
    if (event.key === 'Enter') this.name(value);
  }

  protected name(value: string): void {
    if (!this.writing()) return;
    this.writing.set(false);
    if (value.trim()) this.pick(value.trim());
  }
}
