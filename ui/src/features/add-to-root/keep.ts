import { ChangeDetectionStrategy, Component, computed, inject, input, linkedSignal, output, resource, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { addToRoot as copy } from '../../copy/add-to-root';
import { fill } from '../../copy/es';
import { Focus } from './focus';
import type { AdditionAs, AdditionOptions, AdditionOutcome, AdditionRoot, AdditionTarget, Resolution } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { type KeepChoice, choices, knowersAt, learnedAt, movesLine, proposed, reachedChange } from '../../rules/add-to-root';
import type { OpenAddition } from '../../state/add-to-root.store';
import { AddToRoot } from '../../state/add-to-root.store';
import { CommentsStore } from '../../state/comments.store';
import { EditorBridge } from '../../state/editor-bridge';
import { WorkStore } from '../../state/work.store';
import { Waits } from '../../shared/waits';
import { Wait } from '../../shared/wait';
import { type Answer, ConflictStep } from './conflict';
import { KeepOptions } from './keep-options';
import { SourceLine } from './source-line';
import type { Added } from './added';

type Conflict = AdditionOutcome & { kind: 'conflict' };

/** The field last chosen for each type of root, while the app runs. */
const lastField = new Map<string, string>();

/** Step 2: how the words are kept, what exactly is kept, and what to do when the sheet says something else. */
@Component({
  selector: 'vv-keep-step',
  host: { '(keydown)': 'key($event)' },
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [Focus, ConflictStep, KeepOptions, KiButton, SourceLine, Wait, Waits],
  templateUrl: './keep.html',
  styleUrl: './keep.css',
})
export class KeepStep {
  readonly request = input.required<OpenAddition>();
  readonly options = input.required<AdditionOptions>();
  readonly root = input.required<AdditionRoot>();
  readonly workId = input.required<string>();
  readonly added = output<Added>();
  readonly closed = output<void>();
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly comments = inject(CommentsStore);
  private readonly bridge = inject(EditorBridge);
  private readonly store = inject(AddToRoot);
  protected readonly copy = copy;

  protected readonly target = resource({
    params: () => ({ work: this.workId(), root: this.root().id }),
    loader: ({ params }) => this.engine.additionTarget(params.work, params.root),
  });
  private readonly loaded = computed<AdditionTarget | null>(() => (this.target.hasValue() ? this.target.value() : null));
  private readonly block = computed(() => Boolean(this.request().source.blockId));
  protected readonly offered = computed(() => {
    const target = this.loaded();
    return target ? choices(target, this.request().source.words, this.block()) : [];
  });
  protected readonly choice = linkedSignal<KeepChoice>(() => proposed(this.offered(), this.block()));
  protected readonly fields = computed(() => this.loaded()?.fields ?? []);
  protected readonly field = linkedSignal(() => {
    const last = lastField.get(this.root().typeId);
    const fields = this.fields();
    // The one used last for this type, else the first that says nothing yet, so that ↵ ↵ asks nothing.
    return (fields.find((field) => field.key === last) ?? fields.find((field) => !field.value) ?? fields[0])?.key ?? '';
  });
  private readonly discoveries = resource({
    params: () => this.workId(),
    loader: ({ params }) => this.engine.discoveries(params).catch(() => null),
  });
  /** The part the sentence is in, among those of the work's moments. */
  private readonly open = computed(() => learnedAt(this.discoveries.hasValue() ? this.discoveries.value() : null, this.request().source.document ?? ''));
  protected readonly knowers = computed(() => knowersAt(this.loaded()?.knowers ?? [], this.open()));
  protected readonly moves = computed(() => movesLine(this.open(), this.root().id, this.who(), this.suspects()));
  protected readonly who = linkedSignal(() => {
    const words = this.request().source.words;
    const named = this.knowers().find((one) => [one.name, ...one.aliases, one.name.split(' ')[0] ?? ''].some((name) => name && words.includes(name)));
    return (named ?? this.knowers()[0])?.id ?? '';
  });
  protected readonly suspects = signal(false);
  protected readonly text = linkedSignal(() => this.request().source.words);
  protected readonly conflict = signal<Conflict | null>(null);
  /** Leaving a comment needs the selection of the open part. */
  protected readonly canComment = computed(() => Boolean(this.bridge.editor?.commentSelection()) && !this.block() && !this.request().source.fromAi);
  protected readonly answer = linkedSignal<Answer>(() => (this.canComment() ? 'comment' : this.conflict()?.since ? 'since' : 'replace'));
  protected readonly answers = computed(() => {
    const conflict = this.conflict();
    const all: { value: Answer; label: string; help: string }[] = [];
    if (this.canComment()) all.push({ value: 'comment', label: copy.keepSheet, help: '' });
    if (conflict?.since) {
      const help = fill(copy.changesFromHelp, { value: conflict.existing });
      all.push({ value: 'since', label: fill(copy.changesFrom, { label: conflict.since }), help });
    }
    all.push({ value: 'replace', label: copy.changeSheet, help: copy.changeSheetHelp });
    return all;
  });
  protected readonly labels = computed(() => {
    const target = this.loaded();
    const count = this.options().occurrences;
    const times = count === 1 ? copy.times.one : fill(copy.times.many, { count: String(count) });
    return {
      learns: { label: target?.learns ?? '', help: '' },
      together: { label: target?.together ?? '', help: '' },
      alias: { label: copy.alias, help: count ? fill(copy.aliasHelp, { count: times }) : copy.aliasHelpPlain },
      field: { label: copy.field, help: '' },
      quote: { label: copy.quote, help: copy.quoteHelp },
    } satisfies Record<KeepChoice, { label: string; help: string }>;
  });
  protected readonly since = computed(() => {
    const label = this.options().source;
    return label ? fill(copy.learnsSince, { label }) : '';
  });
  protected readonly inText = computed(() => [this.text(), this.options().source].filter(Boolean).join(' · '));
  protected readonly inSheet = computed(() => [this.conflict()?.existing, this.conflict()?.existingFrom].filter(Boolean).join(' · '));
  protected readonly busy = signal(false);
  protected readonly failed = signal(false);

  protected read(event: Event): string {
    return (event.target as HTMLInputElement).value;
  }

  private keep(): AdditionAs {
    switch (this.choice()) {
      case 'learns': return { kind: 'learns', who: this.who(), suspects: this.suspects() };
      case 'field': return { kind: 'field', key: this.field() };
      case 'alias': return { kind: 'alias' };
      case 'together': return { kind: 'together' };
      case 'quote': return { kind: 'quote' };
    }
  }

  /** What is written: the words as they are, unless she summed them up as a fact of the sheet. */
  private kept(): string {
    return this.choice() === 'field' ? this.text().trim() : this.request().source.words;
  }

  protected async add(open: boolean, resolution: Resolution | null = null): Promise<void> {
    if (this.busy() || !this.offered().length) return;
    this.busy.set(true);
    this.failed.set(false);
    try {
      if (await this.reached(open)) return;
      const outcome = await this.engine.addToRoot(this.workId(), {
        source: this.request().source, rootId: this.root().id, keep: this.keep(), text: this.kept(), resolution,
      });
      // Only a field something was written to is remembered, not one she only looked at.
      if (outcome.kind === 'added' && this.choice() === 'field') lastField.set(this.root().typeId, this.field());
      if (outcome.kind === 'added') this.store.remember(outcome.rootId, this.kept());
      this.answered(outcome, open);
    } catch {
      this.failed.set(true);
    } finally {
      this.busy.set(false);
    }
  }

  /** A moment that happens here is kept by «Descubrimientos»' own writer. */
  private async reached(open: boolean): Promise<boolean> {
    const root = this.root();
    const said = { who: this.who(), suspects: this.suspects(), quote: this.request().source.words };
    const change = this.choice() === 'learns' ? reachedChange(this.open(), root.id, said) : null;
    if (!change) return false;
    const receipt = await this.engine.changeDiscovery(this.workId(), root.id, change);
    this.added.emit({ outcome: { kind: 'added', id: receipt.undo, rootId: root.id, name: root.name }, open });
    return true;
  }

  private answered(outcome: AdditionOutcome, open: boolean): void {
    if (outcome.kind === 'added') this.added.emit({ outcome, open });
    else if (outcome.kind === 'conflict') this.conflict.set(outcome);
    else {
      this.closed.emit();
      if (open) void this.work.openMentionRoot(outcome.rootId);
    }
  }

  /** «Seguir»: leave the sheet and comment the sentence, change it from this part on, or change it altogether. */
  protected resolve(): void {
    const answer = this.answer();
    if (answer !== 'comment') {
      void this.add(false, answer);
      return;
    }
    const selection = this.bridge.editor?.commentSelection();
    this.closed.emit();
    if (selection) this.comments.begin(selection.quote, selection.ranges);
  }

  /** ↑ and ↓ move among the choices; ↵ keeps them. */
  protected key(event: KeyboardEvent): void {
    const step = event.key === 'ArrowDown' ? 1 : event.key === 'ArrowUp' ? -1 : 0;
    const radio = (event.target as HTMLElement).closest('[role="radio"]');
    if (step && radio) {
      event.preventDefault();
      this.move(radio, step);
    } else if (event.key === 'Enter' && !event.shiftKey && !(event.target as HTMLElement).closest('ki-select, ki-button')) {
      event.preventDefault();
      if (this.conflict()) this.resolve();
      else void this.add(event.metaKey);
    }
  }

  private move(radio: Element, step: number): void {
    const group = radio.closest('[role="radiogroup"]');
    const all = Array.from(group?.querySelectorAll<HTMLElement>('[role="radio"]') ?? []);
    const next = all[Math.min(all.length - 1, Math.max(0, all.indexOf(radio as HTMLElement) + step))];
    next?.focus();
    next?.click();
  }
}
