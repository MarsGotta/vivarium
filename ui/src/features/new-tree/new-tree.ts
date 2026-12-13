import { ChangeDetectionStrategy, Component, computed, DestroyRef, effect, inject, input, output, signal, viewChild, type ElementRef } from '@angular/core';
import { KiAlert, KiButton, KiConversation, KiMessage, KiPromptInput, KiTextarea } from '@kimen/angular';
import { es } from '../../copy/es';
import type { KitChoice, NewTreeOptions, RootDecision, TreeDraft, TreeReply, Zeed, ZeedField } from '../../engine/bindings';
import { EngineError } from '../../engine/client';
import { Engine } from '../../engine/engine.service';
import { ConnectionsStore } from '../../state/connections.store';
import { SpaceStore } from '../../state/space.store';
import { DictateButton } from '../dictation';
import { TreeDetails } from './tree-details';
import { TreeSeed } from './tree-seed';
import { TurnActivity } from './turn-activity';

const blankZeed: Zeed = { premise: '', centralProblem: '', intention: '' };

@Component({
  selector: 'vv-new-tree',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [DictateButton, KiAlert, KiButton, KiConversation, KiMessage, KiPromptInput, KiTextarea, TreeDetails, TreeSeed, TurnActivity],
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
  protected readonly name = signal('');
  protected readonly form = signal('');
  protected readonly appeared = signal(false);
  protected readonly manual = signal(false);
  protected readonly conversation = signal<TreeDraft | null>(null);
  protected readonly message = signal('');
  /** The fields of the seed the last reply changed: they stay marked until the next turn or until the author edits them. */
  protected readonly changed = signal<readonly ZeedField[]>([]);
  protected readonly sending = signal(false);
  protected readonly saving = signal(false);
  protected readonly error = signal('');
  protected readonly kitId = signal('');
  /** The kit the author chose: the first one until she picks another. */
  protected readonly kit = computed(() => {
    const kits = this.options()?.kits ?? [];
    return kits.find(({ id }) => id === this.kitId()) ?? kits[0];
  });
  protected readonly rootTypes = computed(() => this.kit()?.rootTypes ?? []);
  protected readonly ready = computed(() => !!this.kit() && !!this.name().trim() && !!this.form() && !!this.connections.connection());
  protected readonly hasZeed = computed(() => {
    const zeed = this.conversation()?.zeed;
    return !!zeed && Object.values(zeed).some((text) => text.trim());
  });
  protected readonly service = computed(() => this.copy.service.replace('{kit}', this.kit()?.name ?? ''));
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
      this.chooseKit(options.kits[0]);
      const draft = options.drafts.find(({ id }) => id === this.resumeId());
      if (draft) {
        this.kitId.set(draft.details.kitId);
        this.name.set(draft.details.name);
        this.form.set(draft.details.form);
        this.conversation.set(draft);
        this.appeared.set(true);
      }
    } catch {
      this.error.set(this.copy.error);
    }
  }

  /** Picks a kit, and with it the form it offers first. */
  protected chooseKit(kit: KitChoice | undefined): void {
    if (!kit) return;
    this.kitId.set(kit.id);
    this.form.set(kit.defaultForm);
  }

  protected next(): void {
    const options = this.options();
    const kit = this.kit();
    if (!options || !kit || !this.ready()) return;
    const details = { name: this.name().trim(), kitId: kit.id, form: this.form() };
    this.conversation.update((prior) => prior
      ? { ...prior, details }
      : { id: options.newDraftId, details, turns: [], roots: [], zeed: blankZeed, authored: [] });
    this.manual.set(!this.connections.available());
    this.error.set('');
    this.appeared.set(true);
  }

  protected editZeed(key: keyof Zeed, value: string): void {
    this.changed.update((fields) => fields.filter((field) => field !== key));
    this.conversation.update((draft) => draft && ({
      ...draft,
      zeed: { ...draft.zeed, [key]: value },
      authored: [...new Set([...draft.authored, key])],
    }));
  }

  protected decide(index: number, decision: RootDecision): void {
    this.conversation.update((draft) => draft && ({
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
      this.conversation.update((current) => current && this.withReply(current, question, reply));
      this.changed.set(reply.changed);
      this.message.set('');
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
      this.closed.emit();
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
      this.closed.emit();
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
