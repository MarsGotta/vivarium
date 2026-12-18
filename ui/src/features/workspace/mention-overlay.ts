import { ChangeDetectionStrategy, Component, ElementRef, afterRenderEffect, computed, inject, signal, viewChild } from '@angular/core';
import { KiBadge } from '@kimen/angular';
import { MediaImage } from '../../shared/media-image';
import { es, fill } from '../../copy/es';
import { ChatStore } from '../../state/chat.store';
import { WorkStore } from '../../state/work.store';
import { MentionController } from './mention-controller';

@Component({
  selector: 'vv-mention-overlay',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBadge, MediaImage],
  templateUrl: './mention-overlay.html',
  styleUrl: './mention-overlay.css',
})
export class MentionOverlay {
  protected readonly mentions = inject(MentionController);
  protected readonly copy = es.mentions;
  protected readonly chat = inject(ChatStore);
  private readonly work = inject(WorkStore);
  protected readonly previewLabel = computed(() => fill(this.copy.preview, { name: this.preview()?.name ?? '' }));
  protected readonly preview = computed(() => this.mentions.candidates()[0]?.root);
  protected readonly latest = computed(() => this.mentions.report()?.rows[0]);
  /** The part named as everywhere else («18 · Anya (III)»), by its short name in the tree. */
  private readonly where = computed(() => {
    const row = this.latest();
    return row ? (this.work.work()?.nodes.find((node) => node.id === row.branchId)?.short ?? row.location) : '';
  });
  protected readonly latestLabel = computed(() => fill(this.copy.latest, { location: this.where() }));
  protected readonly badge = computed(() => {
    const status = this.preview()?.status;
    if (status === 'stable') return es.roots.firm;
    if (status === 'deprecated') return es.roots.deprecated;
    return es.roots.draft;
  });
  protected readonly count = computed(() => {
    const count = this.mentions.report()?.rows.length;
    return count === undefined ? null : fill(count === 1 ? this.copy.countOne : this.copy.countMany, { count: String(count) });
  });
  protected readonly groups = computed(() => {
    const report = this.mentions.report();
    if (!report?.groups) return null;
    return fill(this.copy.appears, { groups: String(report.groups), level: report.groups === 1 ? report.noun : report.plural });
  });
  protected readonly totals = computed(() => [this.count(), this.groups()].filter((total): total is string => total !== null));
  protected readonly activeMenuItem = signal(0);
  private readonly menuOpen = viewChild<ElementRef<HTMLButtonElement>>('menuOpen');

  constructor() {
    afterRenderEffect(() => {
      const first = this.menuOpen();
      if (!first) return;
      this.activeMenuItem.set(0);
      first.nativeElement.focus();
    });
  }

  protected showOnMap(id: string): void {
    this.mentions.close();
    this.work.showOnMap(id);
  }

  protected ask(name: string): void {
    this.mentions.close();
    this.chat.askAboutRoot(name);
  }

  protected nameLabel(template: string, name: string): string {
    return fill(template, { name });
  }

  protected pointY(top: number, bottom: number): number {
    return this.above(bottom) ? top : bottom;
  }

  protected above(bottom: number): boolean {
    // The menu has grown to hold the map and the question to the AI, so it needs more room below before it opens upwards.
    return bottom + 320 > window.innerHeight;
  }

  protected menuKey(event: KeyboardEvent): void {
    if (event.metaKey && event.key === 'Enter') {
      this.mentions.open(event, this.mentions.candidates()[0]?.mark);
      return;
    }
    if (event.key !== 'ArrowUp' && event.key !== 'ArrowDown') return;
    if (!(event.currentTarget instanceof HTMLElement)) return;
    const items = [...event.currentTarget.querySelectorAll<HTMLButtonElement>('button')];
    const current = items.indexOf(document.activeElement as HTMLButtonElement);
    const step = event.key === 'ArrowUp' ? -1 : 1;
    event.preventDefault();
    items[(current + step + items.length) % items.length]?.focus();
  }
}
