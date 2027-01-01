import { ChangeDetectionStrategy, Component, computed, effect, inject, untracked } from '@angular/core';
import { es, fill } from '../../../copy/es';
import type { DialectCard, ResourceCard, StyleCard } from '../../../engine/bindings';
import { NormStore } from '../../../state/language/norm.store';
import { AuthorPages } from '../../../state/shell/author-pages';
import { StyleStore } from '../../../state/language/style.store';

interface Line {
  readonly text: string;
  readonly place: string | null;
  readonly quote: string | null;
  readonly note: string | null;
}

/** How many findings the block shows: it stays short, so the check's next steps keep their place in the panel. */
const SHOWN = 3;
/** Past this many parts, a phrase the work repeats says how many, not which. */
const LISTED_PARTS = 3;

/**
 * «Tus topes»: where the checked part goes past the author's caps, leaves its dialect or repeats itself, with quote and place.
 * A short block: the first findings, each in a line or two, and how many more there are.
 */
@Component({
  selector: 'vv-style-findings',
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './style-findings.html',
  styleUrl: './style-findings.css',
})
export class StyleFindings {
  private readonly style = inject(StyleStore);
  private readonly norm = inject(NormStore);
  private readonly pages = inject(AuthorPages);
  protected readonly copy = es.style;

  constructor() {
    // Every new check of the part reads its findings again.
    effect(() => {
      const craft = this.norm.craft();
      untracked(() => (craft ? void this.style.load() : this.style.clear()));
    });
  }

  /** Whether anything shown comes from her caps or her dialect; when nothing does, the block only says what the work repeats. */
  private readonly fromCaps = computed(() => {
    const report = this.style.report();
    return Boolean(report && (report.cards.length > 0 || report.dialectSlips.length > 0));
  });
  protected readonly repeatsOnly = computed(() => !this.fromCaps());
  protected readonly heading = computed(() => {
    const resources = (this.style.report()?.resources.length ?? 0) > 0;
    return !this.fromCaps() ? this.copy.headingRepeats : resources ? this.copy.headingMixed : this.copy.heading;
  });

  protected openCaps(): void {
    void this.pages.showRules('caps');
  }

  protected readonly shown = computed(() => this.lines().slice(0, SHOWN));
  protected readonly more = computed(() => {
    const rest = this.lines().length - SHOWN;
    return rest > 0 ? fill(this.copy.more, { n: String(rest) }) : null;
  });

  private readonly lines = computed<Line[]>(() => {
    const report = this.style.report();
    if (!report) return [];
    return [
      ...report.cards.map((card) => this.cap(card)),
      ...report.dialectSlips.map((slip) => this.slip(slip, report.dialect)),
      ...report.resources.map((resource) => this.resource(resource)),
    ];
  });

  private place(paragraph: number): string {
    return fill(this.copy.place, { n: String(paragraph) });
  }

  private cap(card: StyleCard): Line {
    const text = fill(this.copy[card.kind as 'meanSentence'], { count: String(card.count), limit: String(card.limit), term: card.term ?? '' });
    return { text, place: this.place(card.paragraph), quote: card.quote, note: null };
  }

  private slip(slip: DialectCard, dialect: string | null): Line {
    const kind = slip.kind === 'voseo' ? this.copy.voseo : slip.kind === 'vosotros' ? this.copy.vosotros : this.copy.both;
    const note = [dialect ? fill(this.copy.dialectOf, { dialect }) : '', slip.suggestion ? fill(this.copy.suggestion, { text: slip.suggestion }) : ''].filter(Boolean).join(' ');
    return { text: fill(kind, { form: slip.form }), place: this.place(slip.paragraph), quote: slip.quote, note: note || null };
  }

  private resource(resource: ResourceCard): Line {
    if (resource.kind === 'phrase') {
      const parts = resource.parts.map((part) => part.label).join(', ');
      const many = resource.parts.length > LISTED_PARTS;
      const text = fill(many ? this.copy.phraseMany : this.copy.phrase, { phrase: resource.name, n: String(resource.parts.length), parts });
      return { text, place: null, quote: null, note: null };
    }
    const who = resource.holders.map((holder) => fill(this.copy.holder, { name: holder.name, part: holder.label })).join(', ');
    return { text: fill(this.copy.trait, { name: resource.name, who }), place: null, quote: resource.holders[0]?.quote ?? null, note: null };
  }
}
