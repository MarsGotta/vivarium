import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { KiAlert, KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { AgentNotice } from '../../engine/bindings';
import { MemoryStore } from '../../state/memory.store';
import { MemoryLast } from './memory-last';
import { MemoryList } from './memory-list';
import { MemoryPieces } from './memory-pieces';
import { MemoryTeam } from './memory-team';
import { MemoryTrayEntry } from './memory-tray-entry';

/** The panel's first view: what the team receives, what the last message sent and the author's memories. */
@Component({
  selector: 'vv-memory-overview',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiAlert, KiButton, MemoryLast, MemoryList, MemoryPieces, MemoryTeam, MemoryTrayEntry],
  templateUrl: './memory-overview.html',
  styleUrl: './memory-overview.css',
  host: { '[class.in-settings]': 'space()' },
})
export class MemoryOverview {
  protected readonly store = inject(MemoryStore);
  protected readonly copy = es.memory;
  /** No work is open: only the author space's own layer is shown. */
  readonly space = input(false);
  protected readonly notices = computed(() => (this.store.context()?.notices ?? []).filter((notice) => !this.space() || notice.origin !== 'work'));

  protected noticeText(notice: AgentNotice): string {
    return fill(this.copy.notices[notice.kind], { file: notice.file, origin: this.copy.origins[notice.origin] });
  }
}
