import { ChangeDetectionStrategy, Component, ElementRef, computed, effect, inject, signal, untracked, viewChild } from '@angular/core';
import { KiButton, KiIcon, KiIconButton, KiMenu, KiMenuItem } from '@kimen/angular';
import { es } from '../../copy/es';
import type { Block, BlockEdit, TraitAt, VoiceAction, VoiceTrait, VoiceVersion } from '../../engine/bindings';
import { markdownLine } from '../../rules/markdown';
import { VoiceStore } from '../../state/voice.store';
import { VoiceExampleCard } from './voice-example';
import { VoiceTraitDialogs } from './voice-trait-dialogs';
import { type SaveField, type Saved, VoiceField, outcome } from './voice-field';
import { VoicePassageAdd } from './voice-passage-add';

/** The open trait: its name, «Cómo es», «Cuándo no», «Así suena» and whether the author keeps it. */
@Component({
  selector: 'vv-voice-trait',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton, KiMenu, KiMenuItem, VoiceExampleCard, VoiceField, VoicePassageAdd, VoiceTraitDialogs],
  templateUrl: './voice-trait.html',
  styleUrls: ['./voice-common.css', './voice-trait.css'],
})
export class VoiceTraitPane {
  protected readonly voice = inject(VoiceStore);
  protected readonly copy = es.voice;
  protected readonly line = markdownLine;
  private readonly nameField = viewChild<ElementRef<HTMLInputElement>>('name');

  private readonly page = computed(() => {
    const page = this.voice.page();
    return page.at === 'current' ? page : null;
  });
  protected readonly kindId = computed(() => this.page()?.kind ?? '');
  protected readonly openIndex = computed(() => this.page()?.index ?? 0);
  protected readonly fresh = computed(() => this.page()?.fresh ?? false);
  protected readonly item = computed<VoiceTrait | null>(() => {
    const page = this.page();
    return page && !page.fresh ? this.voice.kind(page.kind)?.items[page.index] ?? null : null;
  });
  /** What a trait without a name yet holds: it joins the list when it has one. */
  private draft: { how: BlockEdit[]; whenNot: BlockEdit[] } = { how: [], whenNot: [] };
  /** Where the trait a draft became is, so that what was still being typed reaches it. */
  private born: number | null = null;
  protected readonly none: readonly Block[] = [];
  protected readonly confirming = signal(false);
  protected readonly versions = signal<readonly VoiceVersion[] | null>(null);
  protected readonly adding = signal<'search' | 'paste' | null>(null);
  protected readonly howKey = computed(() => this.fieldKey('how'));
  protected readonly whenKey = computed(() => this.fieldKey('when'));
  protected readonly saveHow = computed(() => this.saver(this.page()?.index ?? 0, false));
  protected readonly saveWhen = computed(() => this.saver(this.page()?.index ?? 0, true));

  constructor() {
    effect(() => {
      this.howKey();
      untracked(() => {
        this.draft = { how: [], whenNot: [] };
        this.adding.set(null);
        this.versions.set(null);
      });
    });
    effect(() => {
      if (this.fresh()) this.nameField()?.nativeElement.focus();
    });
  }

  private fieldKey(field: string): string {
    const page = this.page();
    return page ? `${page.kind}/${page.fresh ? 'new' : page.index}/${field}` : field;
  }

  private saver(index: number, whenNot: boolean): SaveField {
    const kind = this.page()?.kind ?? '';
    return this.fresh() ? this.drafter(kind, whenNot) : this.writer(kind, index, whenNot);
  }

  /** A field of a trait still without a name keeps its words; once the trait is in the list, they are written to it. */
  private drafter(kind: string, whenNot: boolean): SaveField {
    this.born = null;
    return (edits) => {
      if (this.born !== null) {
        const item = this.voice.kind(kind)?.items[this.born];
        return this.writer(kind, this.born, whenNot)(edits, (whenNot ? item?.whenNot : item?.how) ?? '');
      }
      this.draft[whenNot ? 'whenNot' : 'how'] = edits;
      return Promise.resolve(null);
    };
  }

  private writer(kind: string, index: number, whenNot: boolean): SaveField {
    const now = (): Saved | null => {
      const item = this.voice.kind(kind)?.items[index];
      return item ? (whenNot ? { blocks: item.whenBlocks, was: item.whenNot } : { blocks: item.howBlocks, was: item.how }) : null;
    };
    return async (edits, was) => {
      const saved = await this.voice.change(kind, (view) => {
        const at = this.voice.at(view, index);
        return at && { type: 'writeTrait', at, whenNot, was, edits };
      });
      return outcome(saved, now(), was);
    };
  }

  /** The name was left or entered: a new trait joins the list with it, one already there takes it. */
  protected async named(field: HTMLInputElement): Promise<void> {
    const name = field.value.trim();
    const item = this.item();
    if (!name) {
      field.value = item?.name ?? '';
    } else if (this.fresh()) {
      await this.addTrait(name);
    } else if (item && name !== item.name) {
      await this.change((at) => ({ type: 'nameTrait', at, name }));
    }
  }

  private async addTrait(name: string): Promise<void> {
    const kind = this.kindId();
    this.voice.flush();
    const { how, whenNot } = this.draft;
    if (!await this.voice.change(kind, () => ({ type: 'addTrait', name, how, whenNot }))) return;
    const items = this.voice.kind(kind)?.items.length ?? 1;
    this.born = items - 1;
    this.voice.page.set({ at: 'current', kind, index: items - 1, fresh: false });
  }

  private change(make: (at: TraitAt) => VoiceAction): Promise<boolean> {
    const index = this.page()?.index ?? 0;
    return this.voice.change(this.kindId(), (view) => {
      const at = this.voice.at(view, index);
      return at && make(at);
    });
  }

  protected mark(change: boolean): void {
    this.voice.flush();
    void this.change((at) => ({ type: 'markTrait', at, change }));
  }

  protected chose(event: Event): void {
    const value = (event as CustomEvent<{ value: string }>).detail.value;
    this.voice.flush();
    if (value === 'duplicate') void this.duplicate();
    if (value === 'history') void this.showHistory();
    if (value === 'remove') this.confirming.set(true);
  }

  private async duplicate(): Promise<void> {
    const page = this.page();
    if (page && await this.change((at) => ({ type: 'duplicateTrait', at }))) {
      this.voice.page.set({ ...page, index: page.index + 1 });
    }
  }

  private async showHistory(): Promise<void> {
    const item = this.item();
    if (item) this.versions.set(await this.voice.history(this.kindId(), item.name));
  }

  protected async remove(): Promise<void> {
    this.confirming.set(false);
    if (await this.change((at) => ({ type: 'removeTrait', at }))) this.voice.go({ at: 'overview' });
  }

  protected async restore(id: string): Promise<void> {
    if (await this.voice.change(this.kindId(), () => ({ type: 'restore', id }))) await this.showHistory();
  }

  protected removeExample(example: number): void {
    void this.change((at) => ({ type: 'removeExample', at, example }));
  }

  protected useSentence(example: number, text: string): void {
    void this.change((at) => ({ type: 'replaceExample', at, example, text }));
  }

  protected keep(text: string): void {
    void this.voice.change(this.kindId(), () => ({ type: 'keepPassage', text }));
  }

  /** «Buscar un pasaje» and «Pegar texto» need the trait to be there: without a name, the name is asked for first. */
  protected add(how: 'search' | 'paste'): void {
    if (this.fresh()) this.nameField()?.nativeElement.focus();
    else this.adding.set(how);
  }
}
