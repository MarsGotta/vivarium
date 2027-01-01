import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { KiButton, KiIcon, KiRadio, KiRadioGroup } from '@kimen/angular';
import { agree, es, fill } from '../../copy/es';
import type { VoicePending, VoiceQuote } from '../../engine/bindings';
import { markdownLine } from '../../rules/markdown';
import { voiceExample } from '../../rules/voice/voice';
import { VoiceStore, pendingKey } from '../../state/voice/voice.store';
import { Waits } from '../../shared/waits';
import { GoToSentence } from './go-to-sentence';

type Reason = 'notMe' | 'onlyHere' | 'none';

/** A proposal of a close: what it says now, what it would say and the passages that explain it. Nothing changes until decided. */
@Component({
  selector: 'vv-voice-proposal',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiRadio, KiRadioGroup, Waits],
  templateUrl: './voice-proposal.html',
  styleUrls: ['./voice-common.css', './voice-proposal.css'],
})
export class VoiceProposalPage {
  protected readonly voice = inject(VoiceStore);
  protected readonly copy = es.voice.proposal;
  protected readonly goTo = es.voice.goToSentence;
  private readonly sentences = inject(GoToSentence);
  protected readonly line = markdownLine;
  protected readonly editing = signal(false);
  /** What the author wrote over the proposal before accepting it. */
  protected readonly edited = signal<{ name: string; how: string } | null>(null);
  protected readonly rejecting = signal(false);
  protected readonly reason = signal<Reason>('none');

  protected readonly item = computed(() => {
    const page = this.voice.page();
    return page.at === 'proposal' ? this.voice.pending().find((item) => pendingKey(item) === page.key) ?? null : null;
  });

  protected open(item: VoicePending, quote: VoiceQuote): void {
    const place = { workId: item.workId, branchId: item.branchId, label: item.place, published: null, approved: null, moved: null };
    void this.sentences.go(place, quote.quote);
  }

  private where(item: VoicePending): string {
    return fill(es.voice.pending.where, {
      article: agree({ masculine: 'el', feminine: 'la' }, item.level.gender), noun: item.level.noun, number: item.number === null ? '' : String(item.number),
    }).trim();
  }

  protected from(item: VoicePending): string {
    return fill(this.copy.from, { agent: item.agent ?? es.voice.title, where: this.where(item) });
  }

  protected heading(item: VoicePending): string {
    return item.replaces ? this.copy.changed : this.copy.one;
  }

  protected why(item: VoicePending): string | null {
    const { evidence } = item;
    if (!evidence) return null;
    const values = { accepted: String(evidence.accepted), decided: String(evidence.decided), where: this.where(item) };
    return fill(item.cut ? this.copy.short : es.voice.pending.evidence, values);
  }

  protected parts(quote: VoiceQuote): { before: string; cut: string; after: string } {
    return voiceExample(quote.quote, quote.cut);
  }

  protected onlyHere(item: VoicePending): string {
    return fill(this.copy.onlyHere, { noun: item.level.noun });
  }

  protected chose(event: Event): void {
    this.reason.set((event.currentTarget as HTMLElement & { value: Reason }).value);
  }

  protected async accept(item: VoicePending): Promise<void> {
    const written = this.editing() ? this.edited() : null;
    const edited = written ? [written.name.trim() || item.text, written.how.trim()].join('\n').trim() : null;
    if (await this.voice.decide(item, { kind: 'accept', edited })) this.voice.go({ at: 'overview' });
  }

  protected async reject(item: VoicePending): Promise<void> {
    const reason = this.reason();
    this.rejecting.set(false);
    const done = reason === 'notMe'
      ? await this.voice.decline(item)
      : await this.voice.decide(item, { kind: 'reject', reason: reason === 'onlyHere' ? this.onlyHere(item) : null });
    if (done) this.voice.go({ at: 'overview' });
  }
}
