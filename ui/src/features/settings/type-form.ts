import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { KiButton, KiCheckbox, KiInput, KiOption, KiSelect, KiSwitch } from '@kimen/angular';
import { es } from '../../copy/es';
import type { NumberingMode, TypeInfo, WorkType } from '../../engine/bindings';
import { Waits } from '../../shared/waits';

type Flag = 'publishable' | 'holdsPlan' | 'spansDays' | 'groups' | 'hasScenes';

/** The form that adds a type or changes one: its words, how it numbers, what it does and what it suggests inside. */
@Component({
  selector: 'vv-type-form',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiCheckbox, KiInput, KiOption, KiSelect, KiSwitch, Waits],
  templateUrl: './type-form.html',
  styleUrl: './types-settings.css',
})
export class TypeForm {
  readonly draft = input.required<TypeInfo>();
  readonly others = input.required<readonly WorkType[]>();
  readonly busy = input(false);
  readonly problem = input<string | null>(null);
  readonly edited = output<TypeInfo>();
  readonly saved = output<void>();
  readonly cancelled = output<void>();
  protected readonly copy = es.types;
  protected readonly flags: readonly { key: Flag; label: string }[] = [
    { key: 'publishable', label: es.types.publishable },
    { key: 'holdsPlan', label: es.types.holdsPlan },
    { key: 'spansDays', label: es.types.spansDays },
    { key: 'groups', label: es.types.groups },
    { key: 'hasScenes', label: es.types.hasScenes },
  ];
  protected readonly numberings: readonly { value: NumberingMode; label: string }[] = [
    { value: 'none', label: es.types.numberingNone },
    { value: 'siblings', label: es.types.numberingSiblings },
    { value: 'work', label: es.types.numberingWork },
  ];
  protected readonly canSave = computed(() => {
    const draft = this.draft();
    return draft.label.trim() !== '' && draft.noun.trim() !== '' && draft.plural.trim() !== '';
  });

  protected text(field: 'label' | 'noun' | 'plural', event: Event): void {
    this.edited.emit({ ...this.draft(), [field]: (event.target as HTMLInputElement).value });
  }

  protected choose(field: 'gender' | 'numbering' | 'numerals', event: Event): void {
    this.edited.emit({ ...this.draft(), [field]: (event.target as HTMLInputElement).value });
  }

  protected flip(field: Flag, event: Event): void {
    this.edited.emit({ ...this.draft(), [field]: (event.currentTarget as HTMLKiSwitchElement).checked });
  }

  protected flipChild(id: string, event: Event): void {
    const checked = (event.currentTarget as HTMLKiCheckboxElement).checked;
    const rest = this.draft().children.filter((child) => child !== id);
    this.edited.emit({ ...this.draft(), children: checked ? [...rest, id] : rest });
  }

  protected has(id: string): boolean {
    return this.draft().children.includes(id);
  }
}
