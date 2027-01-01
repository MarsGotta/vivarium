import { NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, ElementRef, afterNextRender, afterRenderEffect, computed, inject, Injector } from '@angular/core';
import { KiButton, KiDetails, KiOption, KiSelect } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { SkillInfo, SkillMode } from '../../engine/bindings';
import { shortSpanishDays } from '../../rules/dates';
import { plainText } from '../../rules/plain';
import { SkillsStore } from '../../state/team/skills.store';
import { Wait } from '../../shared/wait';

const MODES: readonly SkillMode[] = ['always', 'whenNeeded', 'never'];

/** The «Skills» panel of Ajustes: how the chat uses each skill of the space. The skills' own folders are never written. */
@Component({
  selector: 'vv-skills-settings',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDetails, KiOption, KiSelect, NgTemplateOutlet, Wait],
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
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef);
  private readonly injector = inject(Injector);

  /** The skill whose button keeps the keyboard once the list shows where the skill went. */
  private keep: string | null = null;

  constructor() {
    this.skills.refresh();
    afterRenderEffect(() => {
      this.skills.skills();
      if (this.keep !== null && this.focusToggle(this.keep)) this.keep = null;
    });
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

  /** The row keeps the keyboard where it was: after the skill moves in or out of «Ocultas», its button is the one with focus. */
  protected hide(name: string, hidden: boolean): void {
    this.keep = name;
    // A refusal leaves the list as it was: the button is still where it was.
    void this.skills.hide(name, hidden).then(() => {
      if (this.skills.failed()) afterNextRender(() => { if (this.focusToggle(name)) this.keep = null; }, { injector: this.injector });
    });
  }

  private focusToggle(name: string): boolean {
    const row = [...this.host.nativeElement.querySelectorAll<HTMLElement>('.skill')].find((found) => found.querySelector('.name')?.textContent?.trim() === name);
    const button = row?.querySelector<HTMLElement>('ki-button.toggle');
    // A Kimen button keeps its native button in its shadow, once it has rendered: that is what takes the keyboard.
    const ready = (button as (HTMLElement & { componentOnReady?: () => Promise<unknown> }) | undefined)?.componentOnReady?.() ?? Promise.resolve();
    void ready.then(() => (button?.shadowRoot?.querySelector<HTMLElement>('button') ?? button)?.focus());
    return Boolean(button);
  }

  protected choose(name: string, event: Event): void {
    const value = (event.currentTarget as HTMLSelectElement).value;
    const mode = MODES.find((candidate) => candidate === value);
    if (mode) void this.skills.choose(name, mode);
  }
}
