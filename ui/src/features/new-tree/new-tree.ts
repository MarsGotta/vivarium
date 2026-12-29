import { ChangeDetectionStrategy, Component, computed, DestroyRef, effect, inject, input, output, signal, viewChild, type ElementRef } from '@angular/core';
import { KiAlert, KiButton, KiConversation, KiMessage, KiPromptInput } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { KitChoice, NewTreeOptions, RootDecision, TreeDraft, TreeReply, Zeed, ZeedField } from '../../engine/bindings';
import { EngineError } from '../../engine/client';
import { Engine } from '../../engine/engine.service';
import { ConnectionsStore } from '../../state/connections.store';
import { heldForm } from '../../state/held-forms';
import { ModelsStore } from '../../state/models.store';
import { SpaceStore } from '../../state/space.store';
import { DictateButton } from '../dictation';
import { ManualSeed } from './manual-seed';
import { TreeDetails } from './tree-details';
import { NO_TREE, type TreeForm, formOf } from './tree-form';
import { complete } from '../../rules/level-form';
import { TreeSeed } from './tree-seed';
import { TurnActivity } from './turn-activity';
import { Waits } from '../../shared/waits';

const blankZeed: Zeed = { premise: '', centralProblem: '', intention: '' };

@Component({
  selector: 'vv-new-tree',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [DictateButton, KiAlert, KiButton, KiConversation, KiMessage, KiPromptInput, ManualSeed, TreeDetails, TreeSeed, TurnActivity, Waits],
  templateUrl: './new-tree.html',
  styleUrls: ['../../styles/wizard.css', './new-tree.css'],
})
export class NewTree {
  private readonly engine = inject(Engine);
  private readonly space = inject(SpaceStore);
  private readonly destroy = inject(DestroyRef);
  protected readonly connections = inject(ConnectionsStore);
  readonly resumeId = input<string | null>(null);
  readonly closed = output();
  protected readonly copy = es.newTree;
  protected readonly esBack = es.authorSpace.back;
  protected readonly fields = ['premise', 'centralProblem', 'intention'] as const;
  protected readonly options = signal<NewTreeOptions | null>(null);
  /** The tree she is making, kept until it is created, left for later or cancelled. Closing the app leaves its conversation for later. */
  private readonly held = heldForm<TreeForm>(() => `tree/${this.resumeId() ?? ''}`, () => ({ name: es.unsaved.where.tree, keep: () => this.keep() }), NO_TREE);
  protected readonly name = computed(() => this.held().name);
  protected readonly form = computed(() => this.held().form);
  protected readonly appeared = signal(false);
  protected readonly manual = signal(false);
  protected readonly conversation = computed(() => this.held().conversation);
  protected readonly message = computed(() => this.held().message);
  /** The fields of the seed the last reply changed: they stay marked until the next turn or until the author edits them. */
  protected readonly changed = signal<readonly ZeedField[]>([]);
  protected readonly sending = signal(false);
  protected readonly saving = signal(false);
  protected readonly error = signal('');
  /** The kit the author chose: the first one until she picks another. */
  protected readonly kit = computed(() => {
    const kits = this.options()?.kits ?? [];
    return kits.find(({ id }) => id === this.held().kitId) ?? kits[0];
  });
  protected readonly rootTypes = computed(() => this.kit()?.rootTypes ?? []);
  /** Libre is divided as she says; the other species bring their own way. */
  protected readonly divides = computed(() => this.kit()?.id === 'free');
  protected readonly ready = computed(() => !!this.kit() && !!this.name().trim() && !!this.form() && !!this.connections.connection()
    && (!this.divides() || complete(this.held().levels)));
  /** The questions she answers by hand with no AI: the species' three, or the usual two. */
  protected readonly manualFields = computed(() => {
    const names = this.kit()?.zeed ?? [];
    return this.fields.slice(0, names.length || 2).map((key, at) => ({ key, label: names[at] ?? this.copy[key] }));
  });
  protected readonly division = computed(() => this.held().division);
  protected readonly levels = computed(() => this.held().levels);
  protected readonly hasZeed = computed(() => {
    const zeed = this.conversation()?.zeed;
    return !!zeed && Object.values(zeed).some((text) => text.trim());
  });
  private readonly models = inject(ModelsStore);
  private readonly who = computed(() => this.models.namesFor('chat'));
  protected readonly service = computed(() => fill(this.copy.service, { ...this.who(), kit: this.kit()?.name ?? '' }));
  protected readonly thinking = computed(() => fill(this.copy.thinking, this.who()));
  private readonly thread = viewChild<ElementRef<HTMLElement>>('thread');

  constructor() {
    this.connections.refresh();
    effect(() => {
      const area = this.thread()?.nativeElement;
      const turns = this.conversation()?.turns.length ?? 0;
      if (area && turns > 0) requestAnimationFrame(() => { area.scrollTop = area.scrollHeight; });
    });
    void this.load();
  }

  private async load(): Promise<void> {
    try {
      const options = await this.engine.newTreeOptions();
      if (this.destroy.destroyed) return;
      this.options.set(options);
      const draft = options.drafts.find(({ id }) => id === this.resumeId());
      const [kit] = options.kits;
      const first = { kitId: kit?.id ?? '', form: kit?.defaultForm ?? '' };
      if (!this.held.typed()) this.held.begin(draft ? formOf(draft) : { ...NO_TREE, ...first });
      // She was quicker than the options: the name she typed stays, with the kit and the form that are offered first.
      else if (!this.held().kitId) this.held.set({ ...this.held(), ...first });
      this.appeared.set(this.conversation() !== null);
    } catch {
      this.error.set(this.copy.error);
    }
  }

  /** She types or chooses something of the tree. A kit and a form alone are not words of hers to lose. */
  protected change(typed: Partial<TreeForm>): void {
    const next = { ...this.held(), ...typed };
    if (next.name.trim() || next.conversation || next.message.trim()) this.held.set(next);
    else this.held.begin(next);
  }

  /** The conversation goes to the trees left for later; what is left of the form still has to be asked about. */
  private async keep(): Promise<void> {
    const { conversation, message } = this.held();
    if (conversation) await this.engine.saveTreeDraft(conversation);
    if (!conversation || message.trim()) throw new Error('Words the draft does not keep');
  }

  /** The tree is created, left for later or not wanted: nothing of it is left here. */
  protected done(): void {
    this.held.drop();
    this.closed.emit();
  }

  /** Picks a kit, and with it the form it offers first. */
  protected chooseKit(kit: KitChoice): void {
    this.change({ kitId: kit.id, form: kit.defaultForm });
  }

  protected next(): void {
    const options = this.options();
    const kit = this.kit();
    if (!options || !kit || !this.ready()) return;
    const levels = this.divides() ? this.held().levels.map(({ id, singular, plural, gender, numbered }) => ({ id, singular, plural, gender, numbered })) : undefined;
    const details = { name: this.name().trim(), kitId: kit.id, form: this.form(), ...(levels ? { levels } : {}) };
    const prior = this.conversation();
    this.change({ conversation: prior ? { ...prior, details } : { id: options.newDraftId, details, turns: [], roots: [], zeed: blankZeed, authored: [] } });
    this.manual.set(!this.connections.available());
    this.error.set('');
    this.appeared.set(true);
  }

  private converse(change: (draft: TreeDraft) => TreeDraft): void {
    const draft = this.conversation();
    if (draft) this.change({ conversation: change(draft) });
  }

  protected editZeed(key: keyof Zeed, value: string): void {
    this.changed.update((fields) => fields.filter((field) => field !== key));
    this.converse((draft) => ({
      ...draft,
      zeed: { ...draft.zeed, [key]: value },
      authored: [...new Set([...draft.authored, key])],
    }));
  }

  protected decide(index: number, decision: RootDecision): void {
    this.converse((draft) => ({
      ...draft,
      roots: draft.roots.map((root, at) => at === index ? { ...root, decision } : root),
    }));
  }

  protected async send(): Promise<void> {
    const draft = this.conversation();
    const question = this.message().trim();
    if (!draft || !question || this.sending() || !this.connections.available()) return;
    this.error.set('');
    this.sending.set(true);
    this.changed.set([]);
    try {
      const reply = await this.engine.discussTree(draft, question);
      this.converse((current) => this.withReply(current, question, reply));
      this.changed.set(reply.changed);
      this.change({ message: '' });
    } catch {
      this.error.set(this.copy.replyError);
    } finally {
      this.sending.set(false);
    }
  }

  private withReply(draft: TreeDraft, question: string, reply: TreeReply): TreeDraft {
    const zeed = { ...draft.zeed };
    for (const key of this.fields) {
      if (!draft.authored.includes(key) && reply.zeed[key].trim()) zeed[key] = reply.zeed[key];
    }
    const rootKey = (idea: { typeId: string; name: string }) => `${idea.typeId}:${idea.name.trim().normalize().toLocaleLowerCase('es')}`;
    const known = new Set(draft.roots.map(({ idea }) => rootKey(idea)));
    const roots = [...draft.roots];
    for (const idea of reply.roots) {
      const key = rootKey(idea);
      if (known.has(key)) continue;
      known.add(key);
      roots.push({ idea, decision: 'pending' });
    }
    return { ...draft, zeed, roots, turns: [...draft.turns, { question, answer: reply.answer, changed: reply.changed, rootsProposed: reply.rootsProposed }] };
  }

  protected async create(): Promise<void> {
    const draft = this.conversation();
    if (!draft || this.saving() || (!this.manual() && !this.hasZeed())) return;
    this.saving.set(true);
    this.error.set('');
    try {
      const result = await this.engine.createTree(draft);
      this.space.apply(result.library);
      this.space.versionPending.set(result.versionPending);
      this.done();
    } catch (error) {
      this.error.set(error instanceof EngineError && error.code === 'folderTaken' ? this.copy.taken : this.copy.error);
    } finally {
      this.saving.set(false);
    }
  }

  protected async saveForLater(): Promise<void> {
    const draft = this.conversation();
    if (!draft || this.sending() || this.saving()) return;
    this.saving.set(true);
    try {
      await this.engine.saveTreeDraft(draft);
      this.done();
    } catch {
      this.error.set(this.copy.draftError);
    } finally {
      this.saving.set(false);
    }
  }

  protected editDetails(): void {
    this.error.set('');
    this.appeared.set(false);
  }
}
