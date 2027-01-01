import { es, fill } from '../../copy/es';
import type { Timeline, TimelineEvent, TimelinePart, TimelineScene, TimelineThread } from '../../engine/bindings';
import { cardDay, partName } from './timeline-days';
import type { TipText } from '../tip';

const copy = es.timeline;

/** What the outline says happens in a part, or nothing. */
export type PartLine = (part: string) => string;

/** The state of a thread, in words. */
export function threadState(thread: TimelineThread): string {
  if (thread.state === 'closed') return copy.stateClosed;
  if (thread.state === 'abandoned') return copy.stateAbandoned;
  return thread.waiting ? copy.stateWaiting : copy.stateOpen;
}

/** The part a thread closes in, or that it goes on. */
function threadEnd(thread: TimelineThread): string {
  return thread.closes ? fill(copy.closes, { text: thread.closes }) : threadState(thread);
}

/** What each thing on the chronology says when the author points at it: who it is, what happens there, and the figure in words. */
export class TimelineTips {
  constructor(private readonly view: Timeline, private readonly line: PartLine) {}

  part(id: string): TipText | null {
    const part = this.view.parts.find((item) => item.id === id);
    if (!part) return null;
    const day = this.day(part);
    return { title: partName(part), body: this.line(id), foot: [day || copy.days.undated, part.draft ? copy.draftPart : ''].filter(Boolean).join(' · ') };
  }

  episode(label: string): TipText {
    const episode = this.view.episodes.find((item) => item.label === label);
    if (!episode) return { title: label, foot: copy.days.undated };
    const from = cardDay(episode.from);
    return { title: label, foot: episode.to ? fill(copy.days.span, { from, to: cardDay(episode.to).toLocaleLowerCase('es') }) : from };
  }

  event(event: TimelineEvent): TipText {
    const when = event.when ? fill(copy.when, { when: event.when }) : copy.whenMissing;
    return { title: event.root.name, body: this.told(event), foot: when };
  }

  thread(thread: TimelineThread): TipText {
    return { title: thread.root.name, body: thread.opened, foot: thread.plantedIn ? `${fill(copy.plantedIn, { part: thread.plantedIn })} · ${threadState(thread)}` : threadEnd(thread) };
  }

  scene(scene: TimelineScene): TipText {
    const place = [scene.when, scene.place].filter(Boolean).join(' · ');
    return { title: place || es.storyChecks.timeline.noWhen, body: scene.excerpt, foot: scene.present.join(', ') };
  }

  /** The day the part happens, as a card opens with it, or nothing when the plans do not date it. */
  day(part: TimelinePart): string {
    const episode = part.episode === null ? undefined : this.view.episodes[part.episode];
    return episode ? cardDay(episode.from) : '';
  }

  private told(event: TimelineEvent): string {
    const parts = event.toldIn.map((at) => this.view.parts[at]).filter(Boolean).map(partName);
    return parts.length ? `${copy.toldIn} ${new Intl.ListFormat('es').format(parts)}.` : copy.toldNowhere;
  }
}
