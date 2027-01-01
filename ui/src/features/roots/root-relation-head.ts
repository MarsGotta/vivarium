import { ChangeDetectionStrategy, Component, computed, ElementRef, effect, inject, resource, signal, viewChild } from '@angular/core';
import { es } from '../../copy/es';
import { Engine } from '../../engine/engine.service';
import { initials } from '../../rules/names';
import { MediaImage } from '../../shared/media-image';
import { RootStore } from '../../state/roots/root.store';
import { WorkStore } from '../../state/writing/work.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';
import { relationSince } from '../../rules/roots/root-page';
import { RootPageStore } from '../../state/roots/root-page.store';

/** The two people a relationship joins, by a line with its label (Relacion): each one opens its own root. */
@Component({
  selector: 'vv-root-relation-head',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [MediaImage],
  template: `
    <h1 class="sr">{{ roots.view()?.summary?.name }}</h1>
    <div class="joined">
      @if (members(); as pair) {
        <a class="person" href="#" (click)="open($event, pair[0].id)">
          <vv-media-image class="face" bare [thumb]="128" [owner]="pair[0].id" [path]="pair[0].picture"><span class="vv-ini" data-size="lg">{{ initials(pair[0].name) }}</span></vv-media-image><span class="name">{{ short(pair[0].name) }}</span>
        </a>
        <div class="line">
          <span class="rule" aria-hidden="true"></span>
          @if (label(); as text) {
            <span class="label">{{ text }}</span>
            <span class="rule" aria-hidden="true"></span>
          } @else if (adding()) {
            <input #typed class="label-field" [attr.aria-label]="copy.labelWords" [placeholder]="copy.labelWords"
              (keydown.enter)="save(typed.value)" (keydown.escape)="adding.set(false)" (blur)="save(typed.value)"
              spellcheck="false" autocorrect="off" autocapitalize="off" />
            <span class="rule" aria-hidden="true"></span>
          } @else if (editable()) {
            <button type="button" class="add-label" (click)="adding.set(true)">{{ copy.addLabel }}</button>
            <span class="rule" aria-hidden="true"></span>
          }
        </div>
        <a class="person" href="#" (click)="open($event, pair[1].id)">
          <span class="name">{{ short(pair[1].name) }}</span><vv-media-image class="face" bare [thumb]="128" [owner]="pair[1].id" [path]="pair[1].picture"><span class="vv-ini" data-size="lg">{{ initials(pair[1].name) }}</span></vv-media-image>
        </a>
      } @else {
        <span class="title">{{ roots.view()?.summary?.name }}</span>
      }
    </div>
    @if (labelLine(); as line) {
      <p class="vv-meta since">{{ line }}</p>
    }
  `,
  styleUrl: './root-relation-head.css',
})
export class RootRelationHead {
  protected readonly roots = inject(RootStore);
  private readonly work = inject(WorkStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly engine = inject(Engine);
  protected readonly initials = initials;
  protected readonly copy = es.roots;
  private readonly report = resource({
    params: () => {
      const work = this.openWork.id();
      const view = this.roots.view();
      return work && view ? { work, root: view.summary.id, revision: view.revision } : undefined;
    },
    loader: ({ params }) => this.engine.relationScenes(params.work, params.root),
  });
  protected readonly members = computed(() => {
    const [first, second] = this.report.hasValue() ? this.report.value().members : [];
    return first && second ? ([first, second] as const) : null;
  });
  private readonly labelRow = computed(() => this.roots.view()?.fields.find((row) => row.field.key === 'x-vivarium-label'));
  protected readonly label = computed(() => {
    const row = this.labelRow();
    return row ? (this.roots.pendingField(row.field.key) ?? row.values[0] ?? '').trim() : '';
  });
  private readonly page = inject(RootPageStore);
  protected readonly labelLine = computed(() => relationSince(this.page.rootId(), this.page.data()?.label ?? [], this.page.nodes()));
  /** A line with no words offers to add them: it sets the label the map draws. */
  protected readonly editable = computed(() => Boolean(this.labelRow()?.editable) && !this.roots.busy());
  protected readonly adding = signal(false);
  private readonly typed = viewChild<ElementRef<HTMLInputElement>>('typed');

  constructor() {
    effect(() => this.typed()?.nativeElement.focus());
  }

  protected save(words: string): void {
    if (!this.adding()) return;
    this.adding.set(false);
    const text = words.trim();
    if (text) this.roots.changeField('x-vivarium-label', text);
  }

  /** The first name, as the drawing says «Nora» for Nora Vance. */
  protected short(name: string): string {
    return name.split(/\s+/)[0] ?? name;
  }

  protected open(event: Event, id: string): void {
    event.preventDefault();
    void this.work.openMentionRoot(id);
  }
}
