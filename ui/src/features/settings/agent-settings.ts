import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import { MemoryPanel } from '../memory';
import { SkillsSettings } from './skills-settings';

/** The sections of Ajustes about the editorial team: the skills it reads and the memory it is given. */
@Component({
  selector: 'vv-agent-settings',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [MemoryPanel, SkillsSettings],
  template: `
    @switch (section()) {
      @case ('skills') { <vv-skills-settings /> }
      @default { <vv-memory-panel /> }
    }
  `,
})
export class AgentSettings {
  readonly section = input.required<'skills' | 'memory'>();
}
