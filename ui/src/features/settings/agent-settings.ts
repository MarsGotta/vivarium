import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import { MemoryPanel } from '../memory';
import { SkillsSettings } from './skills-settings';
import { TaskModelsSettings } from './task-models-settings';

/** The sections of Ajustes about the editorial team: the models of each task, the skills and the memory. */
@Component({
  selector: 'vv-agent-settings',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [MemoryPanel, SkillsSettings, TaskModelsSettings],
  template: `
    @switch (section()) {
      @case ('skills') { <vv-skills-settings /> }
      @case ('taskModels') { <vv-task-models-settings /> }
      @default { <vv-memory-panel /> }
    }
  `,
})
export class AgentSettings {
  readonly section = input.required<'skills' | 'memory' | 'taskModels'>();
}
