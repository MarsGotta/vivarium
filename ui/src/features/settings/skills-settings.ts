import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { KiOption, KiSelect } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { SkillMode } from '../../engine/bindings';
import { plainText } from '../../rules/plain';
import { SkillsStore } from '../../state/skills.store';

const MODES: readonly SkillMode[] = ['always', 'whenNeeded', 'never'];

/** The «Skills» panel of Ajustes: how the chat uses each skill of the space. The skills' own folders are never written. */
@Component({
  selector: 'vv-skills-settings',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiOption, KiSelect],
  templateUrl: './skills-settings.html',
  styleUrl: './skills-settings.css',
})
export class SkillsSettings {
  protected readonly skills = inject(SkillsStore);
  protected readonly copy = es.skills;
  protected readonly modes = MODES;
  protected readonly plain = plainText;

  constructor() {
    this.skills.refresh();
  }

  protected label(name: string): string {
    return fill(this.copy.mode, { name });
  }

  protected choose(name: string, event: Event): void {
    const value = (event.currentTarget as HTMLSelectElement).value;
    const mode = MODES.find((candidate) => candidate === value);
    if (mode) void this.skills.choose(name, mode);
  }
}
