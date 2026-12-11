import { ChangeDetectionStrategy, Component, inject, resource } from '@angular/core';
import { KiList, KiListItem, KiStatus } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { Engine } from '../../engine/engine.service';
import { describeFinding, fixOfFinding } from '../../rules/health';

interface Check {
  tone: 'warning' | 'success';
  title: string;
  detail: string;
}

/**
 * «Salud del proyecto» of Ajustes.dc.html: the checks of every tree in the space, without AI. They
 * only tell, and never keep anyone from writing.
 */
@Component({
  selector: 'vv-health-settings',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiList, KiListItem, KiStatus],
  templateUrl: './health-settings.html',
  styleUrl: './health-settings.css',
})
export class HealthSettings {
  private readonly engine = inject(Engine);
  protected readonly copy = es.settings;
  protected readonly health = es.health;
  protected readonly checks = resource({
    loader: async (): Promise<Check[]> => {
      const status = await this.engine.spaceStatus();
      if (status.kind !== 'space') return [];
      const found: Check[] = [];
      for (const work of status.works.filter((candidate) => !candidate.missing)) {
        for (const finding of await this.engine.projectHealth(work.id)) {
          found.push({
            tone: 'warning',
            title: fill(this.copy.healthOf, { title: work.title, finding: describeFinding(finding) }),
            detail: fixOfFinding(finding),
          });
        }
      }
      return found;
    },
  });
}
