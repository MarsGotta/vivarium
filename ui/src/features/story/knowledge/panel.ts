import { ChangeDetectionStrategy, Component, computed, input, linkedSignal, output } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { fill } from '../../../copy/es';
import { discoveries as copy } from '../../../copy/discoveries';
import type { Discoveries, DiscoverySecret, Stands } from '../../../engine/bindings';
import { READER, nameOf, partLabel } from '../../../rules/story/discoveries';
import { placedSaid } from '../../../rules/story/discoveries-act';
import { type Choice, choices, heading, planned, soFar, toCome } from '../../../rules/story/discoveries-panel';
import { DiscoveryChoices } from './choices';
import { DiscoveryTrail } from './trail';
import { DiscoveryWritten } from './written';
import { DiscoveryHistory } from './history';
import type { Go, Save, Selection, Written } from './selection';
import { MenuKeys } from '../../../shared/menu-keys';

const TRACES = { named: copy.traceNamed, explained: copy.traceExplained, used: copy.traceUsed } as const;

/** The panel at the right: where a moment goes, or a secret's history and what is left to decide. */
@Component({
  selector: 'vv-discovery-panel',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [DiscoveryChoices, DiscoveryHistory, DiscoveryTrail, DiscoveryWritten, KiButton, KiIcon, KiIconButton, MenuKeys],
  templateUrl: './panel.html',
  styleUrl: './panel.css',
})
export class DiscoveryPanel {
  readonly read = input.required<Discoveries>();
  readonly selection = input.required<Selection>();
  /** What the work's outline says of each part, by branch. */
  readonly summaries = input<ReadonlyMap<string, string>>(new Map());
  readonly written = input<Written | null>(null);
  readonly save = output<Save>();
  readonly go = output<Go>();
  readonly chose = output<Selection>();
  protected readonly copy = copy;
  protected readonly all = linkedSignal({ source: () => this.selection(), computation: () => false });
  protected readonly menu = linkedSignal({ source: () => this.selection(), computation: () => false });
  protected readonly unpointed = computed(() => (this.written()?.secret === this.secret()?.id ? this.written() : null));
  /** In a work of who reads alone, a secret tells where it is named, explained and used, and what can be done. */
  protected readonly guide = computed(() => {
    const [secret, read] = [this.secret(), this.read()];
    if (!secret || !read.readerOnly || !secret.trail.length || this.moment()) return null;
    const early = read.looks.find((look) => look.kind === 'namedFirst' && read.secrets[look.secret] === secret) ?? null;
    const trail = secret.trail.map((one) => ({ ...one, part: partLabel(read, one.at), says: TRACES[one.kind] }));
    return { trail, early, todo: early ? fill(copy.whatToDoDetail, { part: partLabel(read, early.at) }) : '' };
  });

  protected readonly secret = computed<DiscoverySecret | null>(() => {
    const selection = this.selection();
    if (!selection || selection.kind === 'add') return null;
    return this.read().secrets.find((one) => one.id === selection.secret) ?? null;
  });

  /** The person's moment being placed, when the panel is on one that waits. */
  protected readonly moment = computed(() => {
    const [selection, secret] = [this.selection(), this.secret()];
    if (selection?.kind !== 'moment' || !secret) return null;
    const claim = planned(secret, selection.who);
    if (!claim?.planned) return null;
    const { who } = selection;
    const know = claim.planned.know;
    return {
      who,
      know,
      at: claim.planned.at,
      ...heading(this.read(), secret, who, know),
      ...choices(this.read(), { secret, who, all: this.all() }, this.summaries()),
      until: who === READER ? '' : fill(copy.until, { name: nameOf(this.read(), who) }),
      believes: claim.believes ?? '',
      back: selection.fromHistory,
    };
  });

  protected readonly history = computed(() => {
    const secret = this.secret();
    if (!secret || this.moment()) return null;
    const past = soFar(this.read(), secret);
    return { past, coming: toCome(this.read(), secret), unsaid: past.filter((one) => one.at !== null && !one.sentence && !one.who.includes(READER)) };
  });

  protected readonly clueLabel = (part: number | null): string => partLabel(this.read(), part);

  private send(change: Save['change'], said: string): void {
    const secret = this.secret();
    if (secret) this.save.emit({ secret: secret.id, change, said });
  }

  protected place(who: string, know: Stands, choice: Choice | null): void {
    const part = choice?.id ?? null;
    let said: string = copy.undecidedToast;
    if (choice) {
      said = placedSaid(who, know, nameOf(this.read(), who), choice.label);
    }
    this.send({ kind: 'place', who, know, part }, said);
  }

  protected turn(who: string, from: Stands, to: Stands): void {
    this.menu.set(false);
    if (from === to) return;
    const words = to === 'knows' ? copy.stageLearns : copy.stageSuspects;
    this.send({ kind: 'stage', who, from, to }, fill(words, { name: nameOf(this.read(), who) }));
  }

  protected remove(who: string): void {
    this.menu.set(false);
    const secret = this.secret();
    if (secret) this.send({ kind: 'remove', who }, fill(copy.removed, { name: nameOf(this.read(), who), secret: secret.name }));
  }

  protected removeLabel(who: string): string {
    return fill(copy.remove, { name: nameOf(this.read(), who) });
  }

  protected believe(event: Event, who: string, before: string): void {
    const words = (event.target as HTMLInputElement).value.trim();
    if (words !== before) this.send({ kind: 'believes', who, words }, '');
  }

  protected choose(who: string): void {
    const secret = this.secret();
    if (secret) this.chose.emit({ kind: 'moment', secret: secret.id, who, fromHistory: true });
  }

  protected backToHistory(): void {
    const secret = this.secret();
    if (secret) this.chose.emit({ kind: 'history', secret: secret.id });
  }
}
