import { ChangeDetectionStrategy, Component, input, computed, inject, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { PreferenceCard, PreferenceEdit } from '../../../engine/bindings';
import { AuthorPages } from '../../../state/shell/author-pages';
import { HeldForms, heldForm } from '../../../state/library/held-forms';
import { RulesStore } from '../../../state/voice/rules.store';
import { SpaceStore } from '../../../state/library/space.store';
import { ProposalCard } from './proposal-card';
import { RuleCard } from './rule-card';
import { Waits } from '../../../shared/waits';

const BLANK: PreferenceEdit = { rule: '', scene: '', before: '', after: '' };
/** Where the forms of the rules are held, one for each rule and one for a new one. */
const HELD = 'preference/';

/** «Preferencias»: the author's rules for each kind of scene, and the proposals their corrections made. */
@Component({
  selector: 'vv-preferences',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, ProposalCard, RuleCard, Waits],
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
  private readonly pages = inject(AuthorPages);
  /** The rule being written or changed, empty for a new one: the one she left half written, when there is one. */
  protected readonly writing = signal(inject(HeldForms).lastOf(HELD) ?? '');
  protected readonly form = heldForm<PreferenceEdit | null>(
    () => `${HELD}${this.writing()}`,
    () => ({ name: es.unsaved.where.preferences, show: () => this.pages.showRules('preferences') }),
    null,
  );
  /** What the rule says now, once she has been told that it changed since she began. */
  private readonly told = signal<string | null>(null);
  protected readonly notice = computed(() => {
    const now = this.told();
    return this.form() && now !== null ? fill(es.unsaved.changed, { text: now }) : null;
  });
  /** The accepted rules grouped by kind of scene, every scene first. */
  protected readonly groups = computed(() => {
    const groups = new Map<string, PreferenceCard[]>();
    for (const rule of this.rules.preferences()?.rules ?? []) groups.set(rule.scene, [...(groups.get(rule.scene) ?? []), rule]);
    return [...groups.entries()]
      .sort(([a], [b]) => (a === '' ? -1 : b === '' ? 1 : a.localeCompare(b, 'es')))
      .map(([scene, items]) => ({ scene: scene || this.copy.everyScene, items }));
  });

  protected begin(item: PreferenceCard | null): void {
    this.writing.set(item?.id ?? '');
    this.told.set(null);
    if (!this.form.typed()) this.form.begin(item ? editOf(item) : BLANK);
  }

  protected type(field: keyof PreferenceEdit, event: Event): void {
    const target = event.target;
    const current = this.form();
    if (current && (target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement)) {
      this.form.set({ ...current, [field]: target.value });
    }
  }

  protected async save(): Promise<void> {
    const [id, edit] = [this.writing(), this.form()];
    if (!edit || this.changedSince(id)) return;
    const done = id ? await this.rules.edit(id, edit) : await this.rules.add(edit);
    if (done) this.form.drop();
  }

  /** Whether the rule is not the one she began from, and she has not been told what it says now: then she is, and nothing is saved. */
  private changedSince(id: string): boolean {
    const rule = this.rules.preferences()?.rules.find((item) => item.id === id);
    if (!rule) return false;
    const now = JSON.stringify(editOf(rule));
    const words = [rule.rule, rule.scene, rule.before, rule.after].filter(Boolean).join(' · ');
    if (now === JSON.stringify(this.form.begun()) || words === this.told()) return false;
    this.told.set(words);
    return true;
  }
}

function editOf({ rule, scene, before, after }: PreferenceCard): PreferenceEdit {
  return { rule, scene, before, after };
}
