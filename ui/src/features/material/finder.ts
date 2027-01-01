import { ChangeDetectionStrategy, Component, computed, effect, type ElementRef, input, output, signal, viewChild, type WritableSignal } from '@angular/core';
import { KiIcon, KiIconButton, KiInput, KiMenu, KiMenuItem } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { CanonSearchQuery } from '../../engine/bindings';

const FILTER = /(?:^|\s)(habla|a|en):(?:«([^»]*)»|"([^"]*)"|(\S+))/giu;

/** One search: what is said. Who says it, to whom and where are chips, which a root's «Canon» link or a click on a name sets. */
@Component({
  selector: 'vv-canon-finder',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiIconButton, KiInput, KiMenu, KiMenuItem],
  templateUrl: './finder.html',
  styleUrl: './finder.css',
})
export class CanonFinder {
  readonly query = input<CanonSearchQuery | null>(null);
  /** How many lines answer the search, in words, while one is asked. */
  readonly count = input('');
  /** What is open: a thing of the material offers only who speaks, and only where words are spoken. */
  readonly kind = input<string | null>(null);
  readonly speakers = input<readonly string[]>([]);
  readonly asked = output<CanonSearchQuery>();
  readonly cleared = output<void>();
  protected readonly copy = es.canon;
  protected readonly speaker = signal('');
  protected readonly addressee = signal('');
  protected readonly words = signal('');
  protected readonly scene = signal('');

  constructor() {
    // A search that came from elsewhere (a root's lines) fills the fields it used.
    effect(() => {
      const query = this.query();
      if (!query) return;
      this.speaker.set(query.speaker);
      this.addressee.set(query.addressee);
      this.words.set(query.words);
      this.scene.set(query.scene);
    });
  }

  /** The canon keeps its chips; a thing of the material says what it is. */
  protected readonly canon = computed(() => this.kind() === null);
  protected readonly spoken = computed(() => ['interview', 'transcript'].includes(this.kind() ?? ''));
  protected readonly speakerLabel = computed(() => fill(es.material.speaker, { name: this.speaker() || es.material.anyone }));
  protected readonly anyone = es.material.anyone;
  /** The filters that are set besides the words, each one a chip that takes itself off when pressed. */
  protected readonly chips = computed(() => [
    { key: 'speaker', value: this.speaker(), template: this.copy.chipSpeaker },
    { key: 'addressee', value: this.addressee(), template: this.copy.chipAddressee },
    { key: 'scene', value: this.scene(), template: this.copy.chipScene },
  ].filter((chip) => chip.value.trim() && !(this.spoken() && chip.key === 'speaker')).map((chip) => ({
    key: chip.key,
    label: fill(chip.template, { value: chip.value }),
    remove: fill(this.copy.chipRemove, { value: chip.value }),
  })));

  /** The filters not set yet, offered as quiet chips in the field (P18: Habla, A, Dónde; what is said is the field itself). */
  protected readonly offers = computed(() => [
    { key: 'habla', value: this.speaker(), label: this.copy.offerSpeaker },
    { key: 'a', value: this.addressee(), label: this.copy.offerAddressee },
    { key: 'en', value: this.scene(), label: this.copy.offerScene },
  ].filter((offer) => this.canon() && !offer.value.trim()).map((offer) => ({ key: offer.key, label: offer.label, help: fill(this.copy.offerHelp, { filter: offer.label }) })));
  private readonly field = viewChild<ElementRef<HTMLElement & { focus(): void }>>('field');

  /** A quiet chip pressed: its word goes into the field, ready for the name («habla:»). */
  protected offerFilter(key: string): void {
    const words = this.words().trim();
    this.words.set(`${words}${words ? ' ' : ''}${key}:`);
    this.field()?.nativeElement.focus();
  }

  protected pickSpeaker(event: Event): void {
    const { value } = (event as CustomEvent<{ readonly value: string }>).detail;
    this.speaker.set(value === this.anyone ? '' : value);
    this.submit(new Event('submit'));
  }

  protected drop(key: string): void {
    const field = key === 'speaker' ? this.speaker : key === 'addressee' ? this.addressee : this.scene;
    field.set('');
    this.submit(new Event('submit'));
  }

  protected read(event: Event): string {
    const field = event.target;
    return field instanceof HTMLElement && 'value' in field && typeof field.value === 'string' ? field.value : '';
  }

  protected submit(event: Event): void {
    event.preventDefault();
    this.absorbFilters();
    this.asked.emit({
      speaker: this.speaker(), addressee: this.addressee(), words: this.words(), scene: this.scene(), document: null,
    });
  }

  /** «habla:Iris a:Nora en:«sección 2»» typed in the one field become the chips; what is left are the words. */
  private absorbFilters(): void {
    const fields: Record<string, WritableSignal<string>> = { habla: this.speaker, a: this.addressee, en: this.scene };
    let found = false;
    for (const match of this.words().matchAll(FILTER)) {
      fields[(match[1] ?? '').toLocaleLowerCase('es')]?.set((match[2] ?? match[3] ?? match[4] ?? '').trim());
      found = true;
    }
    if (found) this.words.set(this.words().replace(FILTER, ' ').replace(/\s+/g, ' ').trim());
  }

  protected clear(): void {
    for (const field of [this.speaker, this.addressee, this.words, this.scene]) field.set('');
    this.cleared.emit();
  }
}
