import { ChangeDetectionStrategy, Component, DestroyRef, computed, effect, inject, input, signal } from '@angular/core';
import { KiDivider, KiIcon, KiIconButton, KiMenu, KiMenuGroup, KiMenuItem, KiTooltip } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { AddOption, LevelInfo } from '../../engine/bindings';
import { addTip, newBranchLabel } from '../../rules/phrases';
import { ChatStore } from '../../state/chat.store';
import { CommentsStore } from '../../state/comments.store';
import { ShellActions } from '../../state/shell-actions';
import { WorkStore } from '../../state/work.store';

/** The «+» at the head of the tree: where a new branch can go around the open one, or the outline asked of the AI. */
@Component({
  selector: 'vv-navigator-add',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiDivider, KiIcon, KiIconButton, KiMenu, KiMenuGroup, KiMenuItem, KiTooltip],
  templateUrl: './navigator-add.html',
  styleUrl: './navigator-add.css',
})
export class NavigatorAdd {
  readonly levels = input.required<readonly LevelInfo[]>();
  protected readonly store = inject(WorkStore);
  protected readonly chat = inject(ChatStore);
  private readonly comments = inject(CommentsStore);
  private readonly shell = inject(ShellActions);
  protected readonly copy = es.navigator;
  /** Where a branch can be added, around the open one: kept current so the menu opens at once. */
  protected readonly options = signal<AddOption[]>([]);
  protected readonly addHelp = computed(() => addTip(this.levels()));
  protected readonly near = computed(() => fill(this.copy.near, { label: this.store.current()?.label ?? '' }));

  constructor() {
    // «Nueva rama» of the macOS menu adds where this menu offers first: next to the branch that is open.
    const release = this.shell.register('newBranch', () => {
      const first = this.options()[0];
      if (first) void this.store.addBranch(first);
    }, () => this.options().length > 0 && !this.store.editorBusy() && !this.store.roots.active());
    inject(DestroyRef).onDestroy(release);
    effect((onCleanup) => {
      let current = true;
      onCleanup(() => { current = false; });
      void this.store.optionsAround().then((options) => {
        if (current) this.options.set(options);
      }).catch(() => undefined);
    });
  }

  protected optionLabel(option: AddOption): string {
    return newBranchLabel(option);
  }

  protected optionKey(option: AddOption): string {
    return `${option.parent?.id ?? ''}/${option.level.id}`;
  }

  /** What the menu chose: a place for a new branch, or the outline asked of the AI. */
  protected chosen(event: Event): void {
    const { value } = (event as CustomEvent<{ value: string }>).detail;
    if (value === 'outline') {
      this.chat.setText(es.editor.outlinePrompt);
      this.comments.tab.set('chat');
      return;
    }
    const option = this.options().find((candidate) => this.optionKey(candidate) === value);
    if (option) void this.store.addBranch(option);
  }
}
