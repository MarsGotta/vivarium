import { ChangeDetectionStrategy, Component, input, computed, inject, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import type { PreferenceCard, PreferenceEdit } from '../../engine/bindings';
import { RulesStore } from '../../state/rules.store';
import { SpaceStore } from '../../state/space.store';
import { ProposalCard } from './proposal-card';
import { RuleCard } from './rule-card';

const BLANK: PreferenceEdit = { rule: '', scene: '', before: '', after: '' };

/** «Preferencias»: the author's rules for each kind of scene, and the proposals their corrections made. */
@Component({
  selector: 'vv-preferences',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, ProposalCard, RuleCard],
  templateUrl: './preferences.html',
  styleUrl: './rules.css',
  host: { '[class.vv-window]': '!framed()', '[class.framed]': 'framed()', '(keydown.escape)': 'rules.hide()' },
})
export class PreferencesScreen {
  /** Whether it stands in the centre of the workspace, with the lateral and the bar of the work. */
  readonly framed = input(false);
  protected readonly rules = inject(RulesStore);
  private readonly space = inject(SpaceStore);
  protected readonly copy = es.preferences;
  protected readonly common = es.rules;
  protected readonly author = computed(() => {
    const status = this.space.status();
    return status?.kind === 'space' ? status.folder : '';
  });
  /** The rule being written or changed: `null` id is a new one. */
  protected readonly form = signal<{ id: string | null; edit: PreferenceEdit } | null>(null);
  /** The accepted rules grouped by kind of scene, every scene first. */
  protected readonly groups = computed(() => {
    const groups = new Map<string, PreferenceCard[]>();
    for (const rule of this.rules.preferences()?.rules ?? []) groups.set(rule.scene, [...(groups.get(rule.scene) ?? []), rule]);
    return [...groups.entries()]
      .sort(([a], [b]) => (a === '' ? -1 : b === '' ? 1 : a.localeCompare(b, 'es')))
      .map(([scene, items]) => ({ scene: scene || this.copy.everyScene, items }));
  });

  protected begin(item: PreferenceCard | null): void {
    this.form.set({ id: item?.id ?? null, edit: item ? { rule: item.rule, scene: item.scene, before: item.before, after: item.after } : { ...BLANK } });
  }

  protected type(field: keyof PreferenceEdit, event: Event): void {
    const target = event.target;
    const current = this.form();
    if (current && (target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement)) {
      this.form.set({ ...current, edit: { ...current.edit, [field]: target.value } });
    }
  }

  protected async save(): Promise<void> {
    const current = this.form();
    if (!current) return;
    const done = current.id ? await this.rules.edit(current.id, current.edit) : await this.rules.add(current.edit);
    if (done) this.form.set(null);
  }
}
