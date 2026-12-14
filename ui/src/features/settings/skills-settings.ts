import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { KiOption, KiSelect } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { SkillInfo, SkillMode } from '../../engine/bindings';
import { shortSpanishDays } from '../../rules/dates';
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
  private readonly year = new Date().getFullYear();

  constructor() {
    this.skills.refresh();
  }

  /** What a skill is for, in one or two lines: «Guía ·» before a guide's first line, its dates said short. */
  protected description(skill: SkillInfo): string {
    const text = shortSpanishDays(plainText(skill.description), this.year) || this.copy.noDescription;
    return skill.kind === 'guide' ? `${this.copy.guide} · ${text}` : text;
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
