import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import { TextMenu } from '../language';
import { HeldForms } from '../../state/library/held-forms';
import { SpaceStore } from '../../state/library/space.store';
import { AppearanceSettings } from './appearance-settings';
import { ConnectionsSettings } from './connections-settings';
import { DictationSettings } from './dictation-settings';
import { ModelsSettings } from './models-settings';
import { VoiceSettings } from './voice-settings';
import { AgentSettings } from './agent-settings';
import { SpaceSettings } from './space-settings';
import { SpellingSettingsPane } from './spelling-settings';
import { TypesSettings } from './types-settings';

type Section = 'connections' | 'models' | 'voice' | 'skills' | 'memory' | 'dictation' | 'spelling' | 'types' | 'appearance' | 'space';

/** One entry of the window's list, with the icon the design draws for it. */
interface Entry {
  id: Section;
  label: string;
  icon: string;
}

/**
 * The Settings window, as Ajustes.dc.html draws its frame and AjustesSecciones.dc.html the panels. Only
 * the sections that work are listed: the others join as their features land.
 */
@Component({
  selector: 'vv-root',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [
    AgentSettings, AppearanceSettings, ConnectionsSettings, DictationSettings, KiIcon, ModelsSettings,
    SpaceSettings, SpellingSettingsPane, TextMenu, TypesSettings, VoiceSettings,
  ],
  templateUrl: './settings.html',
  styleUrl: './settings.css',
})
export class Settings {
  protected readonly copy = es.settings;
  protected readonly section = signal<Section>('appearance');
  /** The sections that are about the editorial team: the skills it reads and the memory it is given. */
  protected readonly agent = computed(() => {
    const section = this.section();
    return section === 'skills' || section === 'memory' ? section : null;
  });
  protected readonly entries: readonly Entry[] = [
    { id: 'connections', label: this.copy.connections, icon: 'key-round' },
    { id: 'models', label: this.copy.models, icon: 'network' },
    { id: 'voice', label: this.copy.voiceSection, icon: 'feather' },
    { id: 'skills', label: es.skills.heading, icon: 'book-open' },
    { id: 'memory', label: es.memory.heading, icon: 'brain' },
    { id: 'dictation', label: this.copy.dictation, icon: 'mic' },
    { id: 'spelling', label: es.spelling.heading, icon: 'spell-check' },
    { id: 'types', label: es.types.heading, icon: 'layers' },
    { id: 'appearance', label: this.copy.appearance, icon: 'type' },
    { id: 'space', label: this.copy.space, icon: 'folder-open' },
  ];

  constructor() {
    void inject(SpaceStore).load();
    void inject(HeldForms).shareAsSettings().catch(() => undefined);
  }
}
