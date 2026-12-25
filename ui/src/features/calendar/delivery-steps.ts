import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { es } from '../../copy/es';
import type { Delivery, Gender } from '../../engine/bindings';
import { standing } from '../../rules/deliveries';

/** One step of where a part stands. */
interface Step {
  readonly name: string;
  readonly said: string;
  readonly done: boolean;
}

/** «En qué punto está»: draft, approved and published, and what each one means for this part now. */
@Component({
  selector: 'vv-delivery-steps',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <span class="vv-ar-lab">{{ copy.standing }}</span>
    @for (step of steps(); track step.name) {
      <div class="step" [attr.data-done]="step.done ? '' : null"><i aria-hidden="true"></i><span>{{ step.name }}</span><small>{{ step.said }}</small></div>
    }
  `,
  styles: `
    :host { display: flex; flex-direction: column; gap: 12px; padding-top: 16px; border-top: 1px solid var(--vv-line); }
    .vv-ar-lab { margin: 0; }
    .step { display: grid; grid-template-columns: 20px 1fr; gap: 2px 8px; position: relative; }
    .step i { width: 12px; height: 12px; margin: 4px 0 0 2px; box-sizing: border-box; border-radius: 50%; border: 1.5px solid var(--vv-line-2); }
    .step[data-done] i { background: var(--vv-moss); border-color: var(--vv-moss); }
    .step:not(:last-child)::before { content: ''; position: absolute; left: 7px; top: 18px; bottom: -14px; width: 1.5px; background: var(--vv-line-2); }
    .step small { grid-column: 2; font-size: 12px; line-height: 17px; color: var(--vv-ink-3); }
    .step:not([data-done]) span { color: var(--vv-ink-3); }
  `,
})
export class DeliverySteps {
  readonly part = input.required<Delivery>();
  readonly gender = input.required<Gender>();
  protected readonly copy = es.calendar;
  protected readonly steps = computed(() => stepsOf(this.part(), this.gender()));
}

/** The words that change with the gender of what the work publishes. */
function words(gender: Gender): { written: string; ready: string; whenGood: string; changed: string; youPublish: string } {
  const copy = es.calendar;
  return gender === 'masculine'
    ? { written: copy.writtenMasculine, ready: copy.readyMasculine, whenGood: copy.whenGoodMasculine, changed: copy.changedAfterMasculine, youPublish: copy.youPublishMasculine }
    : { written: copy.written, ready: copy.ready, whenGood: copy.whenGood, changed: copy.changedAfter, youPublish: copy.youPublish };
}

function stepsOf(part: Delivery, gender: Gender): Step[] {
  const { states, notStarted, out } = es.calendar;
  const at = standing(part);
  const said = words(gender);
  const published = at === 'published';
  const good = published || at === 'approved';
  return [
    { name: states.draft[gender], said: at === 'unwritten' ? notStarted : said.written, done: at !== 'unwritten' },
    { name: states.approved[gender], said: good ? said.ready : part.reopened ? said.changed : said.whenGood, done: good },
    { name: states.published[gender], said: published ? out : said.youPublish, done: published },
  ];
}
