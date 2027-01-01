import { ChangeDetectionStrategy, Component, computed, inject, input, linkedSignal, output, resource, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { addToRoot as copy } from '../../../copy/add-to-root';
import { fill } from '../../../copy/es';
import { Focus } from './focus';
import type { AdditionAs, AdditionOptions, AdditionOutcome, AdditionRoot, AdditionTarget, Resolution } from '../../../engine/bindings';
import { Engine } from '../../../engine/engine.service';
import { type KeepChoice, type LearnedAt, additionAs, choices, firstField, keepLabels, knowersAt, learnedAt, learnsSinceLine, movesLine, namedIn, proposed, reachedChange } from '../../../rules/roots/add-to-root';
import type { OpenAddition } from '../../../state/roots/add-to-root.store';
import { AddToRoot } from '../../../state/roots/add-to-root.store';
import { CommentsStore } from '../../../state/review/comments.store';
import { DiscoveriesStore } from '../../../state/story/discoveries.store';
import { EditorBridge } from '../../../state/writing/editor-bridge';
import { RootStore } from '../../../state/roots/root.store';
import { WorkStore } from '../../../state/writing/work.store';
import { Waits } from '../../../shared/waits';
import { Wait } from '../../../shared/wait';
import { type Answer, ConflictStep } from './conflict';
import { KeepOptions } from './keep-options';
import { SourceLine } from './source-line';
import type { Added } from './added';
import { OneStop } from '../../../shared/one-stop';

type Conflict = AdditionOutcome & { kind: 'conflict' };

/** The field last chosen for each type of root, while the app runs. */
const lastField = new Map<string, string>();

/** Step 2: how the words are kept, what exactly is kept, and what to do when the sheet says something else. */
@Component({
  selector: 'vv-keep-step',
  host: { '(keydown)': 'key($event)' },
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [Focus, ConflictStep, KeepOptions, KiButton, OneStop, SourceLine, Wait, Waits],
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
  private readonly roots = inject(RootStore);
  private readonly comments = inject(CommentsStore);
  private readonly bridge = inject(EditorBridge);
  private readonly store = inject(AddToRoot);
  private readonly secrets = inject(DiscoveriesStore);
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
  protected readonly field = linkedSignal(() => firstField(this.fields(), lastField.get(this.root().typeId)));
  private readonly discoveries = resource({
    params: () => this.workId(),
    loader: ({ params }) => this.engine.discoveries(params).catch(() => null),
  });
  /** The part the sentence is in, among those of the work's moments. */
  private readonly open = computed(() => learnedAt(this.discoveries.hasValue() ? this.discoveries.value() : null, this.request().source.document ?? ''));
  protected readonly knowers = computed(() => knowersAt(this.loaded()?.knowers ?? [], this.open()));
  protected readonly moves = computed(() => movesLine(this.open(), this.root().id, this.who(), this.suspects()));
  private readonly chosenWho = signal('');
  /** Who she chose, while that person is among those who can; else the one the words name, also once more of them have been read. */
  protected readonly who = computed(() => this.knowers().find((one) => one.id === this.chosenWho())?.id ?? namedIn(this.knowers(), this.request().source.words));
  protected readonly suspects = signal(false);
  protected readonly text = linkedSignal(() => this.request().source.words);
  protected readonly conflict = signal<Conflict | null>(null);
  /** Leaving a comment needs the selection of the open part. */
  protected readonly canComment = computed(() => Boolean(this.bridge.editor?.comments.selection()) && !this.block() && !this.request().source.fromAi);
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
  protected readonly labels = computed(() => keepLabels(this.loaded(), this.options().occurrences));
  protected readonly since = computed(() => learnsSinceLine(this.options().source));
  protected readonly inText = computed(() => [this.text(), this.options().source].filter(Boolean).join(' · '));
  protected readonly inSheet = computed(() => [this.conflict()?.existing, this.conflict()?.existingFrom].filter(Boolean).join(' · '));
  protected readonly busy = signal(false);
  protected readonly failed = signal(false);

  protected chooseWho(id: string): void {
    this.chosenWho.set(id);
  }

  protected read(event: Event): string {
    return (event.target as HTMLInputElement).value;
  }

  private keep(): AdditionAs {
    return additionAs(this.choice(), { who: this.who(), suspects: this.suspects(), field: this.field() });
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
      if (!(await this.roots.savedFirst(this.root().id))) return this.failed.set(true);
      if (await this.reached(open)) return;
      const outcome = await this.store.keep(this.workId(), {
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

  /** The work's moments as the part of the sentence stands in them: she may add before they have been read. */
  private async moments(): Promise<LearnedAt | null> {
    const read = this.discoveries.hasValue() ? this.discoveries.value() : await this.engine.discoveries(this.workId()).catch(() => null);
    return learnedAt(read, this.request().source.document ?? '');
  }

  /** A moment that happens here is kept by «Descubrimientos»' own writer. */
  private async reached(open: boolean): Promise<boolean> {
    const root = this.root();
    const said = { who: this.who(), suspects: this.suspects(), quote: this.request().source.words };
    const change = this.choice() === 'learns' ? reachedChange(await this.moments(), root.id, said) : null;
    if (!change) return false;
    const receipt = await this.secrets.change(this.workId(), root.id, change);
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
    const selection = this.bridge.editor?.comments.selection();
    this.closed.emit();
    if (selection) this.comments.begin(selection.quote, selection.ranges);
  }

  /** ↵ keeps what is chosen. */
  protected key(event: KeyboardEvent): void {
    if (event.key !== 'Enter' || event.shiftKey || (event.target as HTMLElement).closest('ki-select, ki-button')) return;
    event.preventDefault();
    if (this.conflict()) this.resolve();
    else void this.add(event.metaKey);
  }
}
