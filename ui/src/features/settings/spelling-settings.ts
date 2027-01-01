import { ChangeDetectionStrategy, Component, inject, signal } from '@angular/core';
import { KiButton, KiIcon, KiIconButton, KiInput, KiSwitch } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { NormKind } from '../../engine/bindings';
import { SpellingStore } from '../../state/language/spelling.store';
import { Waits } from '../../shared/waits';
import { Wait } from '../../shared/wait';

@Component({
  selector: 'vv-spelling-settings',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton, KiInput, KiSwitch, Waits, Wait],
  templateUrl: './spelling-settings.html',
  styleUrl: './spelling-settings.css',
})
export class SpellingSettingsPane {
  protected readonly spelling = inject(SpellingStore);
  protected readonly copy = es.spelling;
  protected readonly draft = signal({ value: '' });

  protected async toggle(event: Event): Promise<void> {
    const control = event.currentTarget as HTMLKiSwitchElement;
    if (!await this.spelling.change({ kind: 'enable', enabled: control.checked })) {
      control.checked = this.spelling.settings.value()?.enabled ?? false;
    }
  }

  protected readonly rules: readonly NormKind[] = ['dash', 'quotes', 'opening', 'dots', 'space'];

  protected ruleOn(rule: NormKind): boolean {
    return !this.spelling.settings.value()?.normDisabled.includes(rule);
  }

  protected async switchRule(rule: NormKind, event: Event): Promise<void> {
    const control = event.currentTarget as HTMLKiSwitchElement;
    if (!await this.spelling.change({ kind: 'normRule', rule, enabled: control.checked })) control.checked = this.ruleOn(rule);
  }

  protected editWord(value: string): void {
    this.draft.set({ value });
  }

  protected async add(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    const submitted = this.draft();
    const word = submitted.value.trim();
    // A receipt can clear only the draft submitted with that save, even if the same word was retyped.
    if (word && await this.spelling.change({ kind: 'add', word }) && this.draft() === submitted) this.editWord('');
  }

  protected remove(word: string): void {
    void this.spelling.change({ kind: 'remove', word });
  }

  protected removeLabel(word: string): string {
    return fill(this.copy.remove, { word });
  }
}
