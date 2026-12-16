import { NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton, KiDetails, KiOption, KiSelect } from '@kimen/angular';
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
  imports: [KiButton, KiDetails, KiOption, KiSelect, NgTemplateOutlet],
  templateUrl: './skills-settings.html',
  styleUrl: './skills-settings.css',
})
export class SkillsSettings {
  protected readonly skills = inject(SkillsStore);
  protected readonly copy = es.skills;
  protected readonly modes = MODES;
  protected readonly visible = computed(() => this.skills.skills().filter((skill) => !skill.hidden));
  protected readonly hiddenSkills = computed(() => this.skills.skills().filter((skill) => skill.hidden));
  protected readonly hiddenTitle = computed(() => fill(this.copy.hiddenGroup, { count: String(this.hiddenSkills().length) }));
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

  protected toggleLabel(name: string, hidden: boolean): string {
    return fill(hidden ? this.copy.showLabel : this.copy.hideLabel, { name });
  }

  protected hide(name: string, hidden: boolean): void {
    void this.skills.hide(name, hidden);
  }

  protected choose(name: string, event: Event): void {
    const value = (event.currentTarget as HTMLSelectElement).value;
    const mode = MODES.find((candidate) => candidate === value);
    if (mode) void this.skills.choose(name, mode);
  }
}
