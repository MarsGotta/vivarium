import { ChangeDetectionStrategy, Component, DestroyRef, computed, effect, inject, input, signal } from '@angular/core';
import { KiDivider, KiIcon, KiIconButton, KiMenu, KiMenuGroup, KiMenuItem, KiTooltip } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { AddOption, BranchNode, TypeInfo } from '../../../engine/bindings';
import { addTip, newBranchLabel } from '../../../rules/phrases';
import { ChatStore } from '../../../state/team/chat.store';
import { CommentsStore } from '../../../state/review/comments.store';
import { ShellActions } from '../../../state/shell/shell-actions';
import { RootStore } from '../../../state/roots/root.store';
import { TreeStore } from '../../../state/writing/tree.store';
import { EditorSessionStore } from '../../../state/writing/editor-session.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';

/** The «+» at the head of the tree: where a new branch can go around the open one, or the outline asked of the AI. */
@Component({
  selector: 'vv-navigator-add',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiDivider, KiIcon, KiIconButton, KiMenu, KiMenuGroup, KiMenuItem, KiTooltip],
  templateUrl: './navigator-add.html',
  styleUrl: './navigator-add.css',
})
export class NavigatorAdd {
  readonly levels = input.required<readonly TypeInfo[]>();
  protected readonly tree = inject(TreeStore);
  private readonly session = inject(EditorSessionStore);
  protected readonly openWork = inject(OpenWorkStore);
  private readonly roots = inject(RootStore);
  protected readonly chat = inject(ChatStore);
  private readonly comments = inject(CommentsStore);
  private readonly shell = inject(ShellActions);
  protected readonly copy = es.navigator;
  /** Where a branch can be added, around the open one: kept current so the menu opens at once. */
  protected readonly options = signal<AddOption[]>([]);
  protected readonly addHelp = computed(() => addTip(this.levels()));
  /** The options by the place they put the new branch: inside the open one first, then beside it. */
  protected readonly places = computed(() => {
    // A document of the work is open beside no branch: what is offered then is headed by the branch it goes beside.
    const open = this.openWork.work()?.nodes.find((node) => node.id === this.session.current()?.id);
    const places: { id: string; label: string; options: AddOption[] }[] = [];
    for (const option of this.options()) {
      const id = option.parent?.id ?? '';
      let place = places.find((candidate) => candidate.id === id);
      if (!place) {
        place = { id, label: option.parent ? this.heading(option.parent, open) : '', options: [] };
        places.push(place);
      }
      place.options.push(option);
    }
    return places;
  });

  constructor() {
    // «Nueva rama» of the macOS menu adds where this menu offers first: next to the branch that is open.
    const release = this.shell.register('newBranch', () => {
      const first = this.options()[0];
      if (first) void this.tree.addBranch(first);
    }, () => this.options().length > 0 && !this.session.editorBusy() && !this.roots.active());
    inject(DestroyRef).onDestroy(release);
    effect((onCleanup) => {
      let current = true;
      onCleanup(() => { current = false; });
      void this.tree.optionsAround().then((options) => {
        if (current) this.options.set(options);
      }).catch(() => undefined);
    });
  }

  /** What goes inside a branch is headed by it; what goes beside the open one, by the open one, not by what will hold it. */
  private heading(parent: NonNullable<AddOption['parent']>, open: BranchNode | undefined): string {
    return parent.id === open?.id ? fill(this.copy.inside, { label: parent.label }) : fill(this.copy.near, { label: open?.label ?? parent.label });
  }

  protected optionLabel(option: AddOption): string {
    return newBranchLabel(option);
  }

  protected optionKey(option: AddOption): string {
    return `${option.parent?.id ?? ''}/${option.level?.id ?? ''}`;
  }

  /** What the menu chose: a place for a new branch, or the outline asked of the AI. */
  protected chosen(event: Event): void {
    const { value } = (event as CustomEvent<{ value: string }>).detail;
    if (value === 'outline') {
      this.chat.setText(es.editor.outlinePrompt);
      this.comments.showTab('chat');
      return;
    }
    const option = this.options().find((candidate) => this.optionKey(candidate) === value);
    if (option) void this.tree.addBranch(option);
  }
}
