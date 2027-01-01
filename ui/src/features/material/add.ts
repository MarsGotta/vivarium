import { ChangeDetectionStrategy, Component, computed, ElementRef, inject, input, output, signal, viewChild } from '@angular/core';
import { KiAlert, KiButton, KiDialog, KiFileUpload, KiIcon, KiIconButton, KiInput } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { iconOf } from '../../rules/material/material';
import { Waits } from '../../shared/waits';
import type { MaterialPreview } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { MAX_MATERIAL_BYTES } from '../../engine/media-bytes';
import { MaterialStore } from '../../state/material/material.store';

interface Chosen {
  /** Read each time it is sent: its bytes are never kept here. */
  readonly file: File;
  /** What it will be called; the file's own name until the author writes another. */
  readonly title: string;
  /** Null when the file cannot be read. */
  readonly preview: MaterialPreview | null;
}

const LINK = /^https?:\/\/\S+$/iu;

const stemOf = (name: string): string => name.replace(/\.[^.]*$/u, '') || name;

const tooBig = (file: File): boolean => file.size > MAX_MATERIAL_BYTES;

/** The name the engine reads: the title, with no slash to cut it, and the file's own extension. */
function nameOf({ file, title }: Chosen): string {
  const extension = file.name.slice(stemOf(file.name).length);
  return `${title.replace(/[/\\]/gu, ' ').trim() || stemOf(file.name)}${extension}`;
}

/** «Añadir material»: files dragged or chosen and a link pasted, and what each would be, before anything is added. */
@Component({
  selector: 'vv-material-add',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiAlert, KiButton, KiDialog, KiFileUpload, KiIcon, KiIconButton, KiInput, Waits],
  templateUrl: './add.html',
  styleUrl: './add.css',
})
export class MaterialAdd {
  readonly workId = input.required<string>();
  readonly closed = output<void>();
  /** The last thing added, to open it. */
  readonly added = output<string>();

  private readonly engine = inject(Engine);
  private readonly material = inject(MaterialStore);
  private readonly upload = viewChild('uploadElement', { read: ElementRef });
  protected readonly copy = es.material;
  protected readonly files = signal<readonly Chosen[]>([]);
  protected readonly link = signal('');
  protected readonly failedLink = signal('');
  protected readonly iconOf = iconOf;
  protected readonly linkFailed = signal(false);
  protected readonly busy = signal(false);
  /** Several pictures chosen together go in as one thing. */
  protected readonly set = computed(() => {
    const pictures = this.files().filter((file) => file.preview?.kind === 'image');
    return pictures.length > 1 ? pictures : [];
  });
  /** What the set will be called; the first picture's name until the author writes another. */
  private readonly setName = signal<string | null>(null);
  protected readonly setTitle = computed(() => this.setName() ?? this.set()[0]?.title ?? '');
  protected readonly setWords = computed(() => fill(this.copy.pictures, { count: String(this.set().length) }));
  /** Files chosen and not read yet: nothing is added until each says what it is. */
  private readonly reading = signal(0);
  protected readonly ready = computed(() => this.reading() === 0 && (this.files().some((file) => file.preview) || this.link() !== ''));

  protected async chose(event: Event): Promise<void> {
    const detail = (event as CustomEvent<{ readonly files: readonly { readonly file: File }[] }>).detail;
    this.reading.update((left) => left + detail.files.length);
    for (const { file } of detail.files) {
      await this.take(file);
      this.reading.update((left) => left - 1);
    }
  }

  private async take(file: File): Promise<void> {
    const preview = tooBig(file) ? null : await this.engine.previewMaterial(file).catch(() => null);
    this.files.update((files) => [...files, { file, title: stemOf(file.name), preview }]);
  }

  /** A link pasted anywhere in the box. */
  protected paste(event: ClipboardEvent): void {
    const text = event.clipboardData?.getData('text/plain').trim() ?? '';
    if (!LINK.test(text)) return;
    event.preventDefault();
    this.linkFailed.set(false);
    this.link.set(text);
  }

  protected rename(at: number, event: Event): void {
    const field = event.target as HTMLInputElement;
    this.files.update((files) => files.map((file, index) => (index === at ? { ...file, title: field.value } : file)));
  }

  protected renameSet(event: Event): void {
    this.setName.set((event.target as HTMLInputElement).value);
  }

  protected takeOutSet(): void {
    const taken = new Set(this.set());
    this.files.update((files) => files.filter((file) => !taken.has(file)));
    this.setName.set(null);
  }

  protected inSet(file: Chosen): boolean {
    return this.set().includes(file);
  }

  protected takeOut(at: number): void {
    this.files.update((files) => files.filter((_, index) => index !== at));
  }

  protected readonly setTakeOut = computed(() => fill(this.copy.takeOut, { name: this.setTitle() }));

  protected takeOutLabel(file: Chosen): string {
    return fill(this.copy.takeOut, { name: file.title });
  }

  protected unreadableHeading(name: string): string {
    return fill(this.copy.unreadableTitle, { name });
  }

  /** Why a file cannot be added. */
  protected refusal({ file }: Chosen): { readonly heading: string; readonly detail: string } {
    if (tooBig(file)) return { heading: fill(this.copy.tooBigTitle, { name: file.name }), detail: this.copy.tooBig };
    return { heading: this.unreadableHeading(file.name), detail: this.copy.unreadable };
  }

  /** «Entrevista · 6 min · hablan 2 personas». */
  protected said(preview: MaterialPreview): string {
    const speaking = preview.speakers === 1 ? this.copy.speakingOne : fill(this.copy.speaking, { count: String(preview.speakers) });
    return [
      this.copy.kinds[preview.kind as keyof typeof this.copy.kinds],
      preview.minutes ? fill(this.copy.minutes, { count: String(preview.minutes) }) : '',
      preview.speakers ? speaking : '',
    ].filter(Boolean).join(' · ');
  }

  /** Each file goes in on its own, so one that cannot does not hold the others back. */
  protected async add(): Promise<void> {
    if (this.busy() || !this.ready()) return;
    this.busy.set(true);
    const { made, left } = await this.addFiles();
    const last = await this.addLink() ?? made;
    this.files.set(left);
    this.busy.set(false);
    if (last) this.added.emit(last);
    if (!left.length && !this.linkFailed()) this.closed.emit();
  }

  /** The set of pictures first, then each of the others: the last one made and those that could not be. */
  private async addFiles(): Promise<{ readonly made: string | null; readonly left: Chosen[] }> {
    const set = this.set();
    let made = set.length ? await this.addSet(set) : null;
    const left = set.length && !made ? [...set] : [];
    for (const file of this.files().filter((item) => !set.includes(item))) {
      const one = file.preview ? await this.material.add(this.workId(), nameOf(file), file.file).catch(() => null) : null;
      if (one) made = one;
      else left.push({ ...file, preview: null });
    }
    return { made, left };
  }

  private addSet(set: readonly Chosen[]): Promise<string | null> {
    const title = this.setTitle().trim() || stemOf(set[0]?.file.name ?? '');
    return this.material.addPictures(this.workId(), title, set.map(({ file }) => file)).catch(() => null);
  }

  private async addLink(): Promise<string | null> {
    const link = this.link();
    if (!link) return null;
    const made = await this.material.addLink(this.workId(), link).catch(() => null);
    this.linkFailed.set(made === null);
    this.failedLink.set(link);
    this.link.set('');
    return made;
  }

  /** «Elegir otro archivo»: what could not be read is forgotten and the picker opens again. */
  protected again(): void {
    this.files.update((files) => files.filter((file) => file.preview));
    this.linkFailed.set(false);
    const host = this.upload()?.nativeElement as HTMLElement | undefined;
    host?.shadowRoot?.querySelector<HTMLElement>('button, input[type="file"]')?.click();
  }

  protected cancel(): void {
    if (!this.busy()) this.closed.emit();
  }
}
