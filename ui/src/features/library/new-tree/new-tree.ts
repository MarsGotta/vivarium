import { ChangeDetectionStrategy, Component, computed, DestroyRef, effect, inject, input, output, signal, viewChild, type ElementRef } from '@angular/core';
import { KiAlert, KiButton, KiConversation, KiMessage, KiPromptInput } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { KitChoice, NewTreeOptions, RootDecision, TreeDraft, TreeReply, Zeed, ZeedField } from '../../../engine/bindings';
import { EngineError } from '../../../engine/error';
import { Engine } from '../../../engine/engine.service';
import { ConnectionsStore } from '../../../state/team/connections.store';
import { HeldForms, heldForm } from '../../../state/library/held-forms';
import { ModelsStore } from '../../../state/team/models.store';
import { TreesStore } from '../../../state/library/trees.store';
import { DictateButton } from '../../language';
import { ManualSeed } from './manual-seed';
import { TreeDetails } from './tree-details';
import { NO_TREE, type TreeForm, formOf } from './tree-form';
import { complete } from '../../../rules/tree/level-form';
import { TreeSeed } from './tree-seed';
import { TurnActivity } from './turn-activity';
import { Thinking } from '../../../shared/thinking';
import { Waits } from '../../../shared/waits';

const blankZeed: Zeed = { premise: '', centralProblem: '', intention: '' };

/** How far from the end of the thread still counts as being at it. */
const NEAR = 24;

/** Keeps the end of the thread in sight as it grows, unless she has gone up to read. */
function followEnd(area: HTMLElement): () => void {
  let end = 0;
  const grown = new ResizeObserver(() => {
    const now = area.scrollHeight - area.clientHeight;
    if (area.scrollTop >= Math.min(end, now) - NEAR) area.scrollTop = now;
    end = now;
  });
  for (const part of [area, ...area.children]) grown.observe(part);
  return () => grown.disconnect();
}

@Component({
  selector: 'vv-new-tree',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [DictateButton, KiAlert, KiButton, KiConversation, KiMessage, KiPromptInput, ManualSeed, Thinking, TreeDetails, TreeSeed, TurnActivity, Waits],
  templateUrl: './new-tree.html',
  styleUrls: ['../../../styles/wizard.css', './new-tree.css'],
})
export class NewTree {
  private readonly engine = inject(Engine);
  private readonly destroy = inject(DestroyRef);
  private readonly trees = inject(TreesStore);
  private readonly forms = inject(HeldForms);
  protected readonly connections = inject(ConnectionsStore);
  readonly resumeId = input<string | null>(null);
  readonly closed = output();
  protected readonly copy = es.newTree;
  protected readonly esBack = es.authorSpace.back;
  protected readonly fields = ['premise', 'centralProblem', 'intention'] as const;
  protected readonly options = signal<NewTreeOptions | null>(null);
  private readonly key = (): string => `tree/${this.resumeId() ?? ''}`;
  /** The tree she is making, kept until it is created, left for later or cancelled. Closing the app leaves its conversation for later. */
  private readonly held = heldForm<TreeForm>(() => this.key(), () => ({ name: es.unsaved.where.tree, keep: () => this.keep() }), NO_TREE);
  protected readonly name = computed(() => this.held().name);
  protected readonly form = computed(() => this.held().form);
  protected readonly appeared = signal(false);
  protected readonly manual = signal(false);
  protected readonly conversation = computed(() => this.held().conversation);
  protected readonly message = computed(() => this.held().message);
  /** The fields of the seed the last reply changed: they stay marked until the next turn or until the author edits them. */
  protected readonly changed = signal<readonly ZeedField[]>([]);
  /** The message she sent, while its answer comes. */
  protected readonly asked = computed(() => this.held().asked);
  protected readonly sending = computed(() => this.asked() !== '');
  /** She stopped the turn under way: that it has no answer is no error. */
  private stopped = false;
  protected readonly saving = signal(false);
  protected readonly error = signal('');
  /** The kit the author chose: the first one until she picks another. */
  protected readonly kit = computed(() => {
    const kits = this.options()?.kits ?? [];
    return kits.find(({ id }) => id === this.held().kitId) ?? kits[0];
  });
  protected readonly rootTypes = computed(() => this.kit()?.rootTypes ?? []);
  /** Libre is divided as she says; the other species bring their own way. */
  protected readonly divides = computed(() => this.kit()?.ownLevels ?? false);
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
  protected readonly who = computed(() => this.models.namesFor('chat'));
  protected readonly service = computed(() => fill(this.copy.service, { ...this.who(), kit: this.kit()?.name ?? '' }));
  protected readonly thinking = computed(() => fill(this.copy.thinking, this.who()));
  private readonly thread = viewChild<ElementRef<HTMLElement>>('thread');

  constructor() {
    this.connections.refresh();
    effect((onCleanup) => {
      const area = this.thread()?.nativeElement;
      if (area) onCleanup(followEnd(area));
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
    const { conversation, message, asked } = this.held();
    if (conversation) await this.trees.saveDraft(conversation);
    if (!conversation || message.trim() || asked) throw new Error('Words the draft does not keep');
    // A quit she refuses after this leaves her in the window: the library, which shows the draft, takes the place of an empty page.
    if (!this.destroy.destroyed) this.closed.emit();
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
    this.stopped = false;
    this.changed.set([]);
    this.change({ message: '', asked: question });
    // The answer is for the form it was asked from, whatever space is open when it comes.
    const answered = this.forms.answering<TreeForm>(this.key());
    // Wherever she was reading, what she sends is seen, and the wait under it.
    const thread = this.thread()?.nativeElement;
    if (thread) thread.scrollTop = thread.scrollHeight;
    try {
      const reply = await this.trees.discuss(draft, question);
      answered((form) => ({ ...form, conversation: form.conversation && this.withReply(form.conversation, question, reply), asked: '' }));
      this.changed.set(reply.changed);
    } catch {
      // No answer came: her message is in the field again, with what she wrote while she waited.
      answered((form) => ({ ...form, message: [question, form.message].filter(Boolean).join('\n\n'), asked: '' }));
      if (!this.stopped) this.error.set(this.copy.replyError);
    }
  }

  /** «Parar»: what she wrote goes back to the field. */
  protected stop(): void {
    this.stopped = true;
    void this.trees.stopReply().catch(() => undefined);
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
      await this.trees.create(draft);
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
      await this.trees.saveDraft(draft);
      const left = this.held();
      this.done();
      if (left.message.trim()) this.holdMessage(draft.id, left);
    } catch {
      this.error.set(this.copy.draftError);
    } finally {
      this.saving.set(false);
    }
  }

  /** The draft has no place for what she has not sent: it waits in its field, and closing the app asks about it. */
  private holdMessage(id: string, left: TreeForm): void {
    this.forms.write(`tree/${id}`, { value: left, begun: { ...left, message: '' }, place: { name: es.unsaved.where.tree } });
  }

  protected editDetails(): void {
    this.error.set('');
    this.appeared.set(false);
  }
}
