// Plain TypeScript, no framework: how a relationship's page tells where the two people are together.
import { fill } from '../../copy/es';
import type { TogetherMember, TogetherPart, TogetherReason, TogetherScene, TogetherWhy } from '../../engine/bindings';

/** The words the page uses for the reasons a scene counts. */
export interface TogetherWords {
  readonly why: Readonly<Record<TogetherWhy, string>>;
  readonly talk: string;
  readonly scene: string;
  readonly open: string;
  readonly said: { readonly setAside: string; readonly setAsideMany: string };
}

const nameOf = (members: readonly TogetherMember[], id: string): string => members.find((member) => member.id === id)?.name ?? id;

export function sceneLabelOf(scene: TogetherScene, words: TogetherWords): string {
  return fill(words.scene, { number: String(scene.number) });
}

export function sceneNameOf(part: TogetherPart, scene: TogetherScene, words: TogetherWords): string {
  return fill(words.open, { location: part.location, number: String(scene.number) });
}

/** Why one member counts in a scene, in a few words: «nombre, habla», or that she said they are not there. */
export function whyOf(reason: TogetherReason, words: TogetherWords): string {
  return reason.said === false ? words.why.excluded : reason.why.map((item) => words.why[item]).join(', ');
}

/** Why each member counts in a scene, quietly: «Nora Vance: nombre, habla · Iris: presente · hablan». */
export function whysOf(members: readonly TogetherMember[], scene: TogetherScene, words: TogetherWords): string {
  const parts = scene.reasons.map((reason) => `${nameOf(members, reason.member)}: ${whyOf(reason, words)}`);
  if (scene.talk) parts.push(words.talk);
  return parts.join(' · ');
}

/** Why a scene the author set aside does not count, in words. */
export function asideOf(members: readonly TogetherMember[], scene: TogetherScene, words: TogetherWords): string {
  const out = scene.reasons.filter((reason) => reason.said === false).map((reason) => nameOf(members, reason.member));
  return fill(out.length === 1 ? words.said.setAside : words.said.setAsideMany, { names: out.join(', ') });
}

export function saidIdOf(part: TogetherPart, scene: TogetherScene): string {
  return `said-${part.branchId.replace(/[^a-z0-9]/gi, '-')}-${scene.number}`;
}

/** The words a row of the latest scenes says who is there with. */
export interface PresenceWords {
  readonly narrates: string;
  readonly talk: string;
  readonly speaks: string;
  readonly named: string;
  readonly there: string;
  readonly aided: string;
}

/** The first name, as the drawing says «Aida» for Aida Barnes. */
export function firstName(name: string): string {
  return name.trim().split(/\s+/)[0] ?? name;
}

type Role = 'narrates' | 'speaks' | 'named' | 'there' | 'aided';

/** What one member does in a scene, in a word: tells it, speaks, is only named, is there because the AI said so and she accepted, or is there. */
function roleOf(why: readonly TogetherWhy[]): Role {
  if (why.includes('narrates')) return 'narrates';
  if (why.includes('speaks')) return 'speaks';
  if (why.includes('aided')) return 'aided';
  return why.every((item) => item === 'named') ? 'named' : 'there';
}

const QUIET_ROLES: Readonly<Record<'named' | 'there' | 'aided', keyof PresenceWords>> = { named: 'named', there: 'there', aided: 'aided' };

/**
 * Who is in a scene, in plain Spanish and by first name (Relacion): «narra Aida, se hablan», «narra Aida, Edith solo se nombra».
 * Deterministic: it says what the scene's reasons say, and nothing a model judged.
 */
export function presenceLine(members: readonly TogetherMember[], scene: TogetherScene, words: PresenceWords): string {
  const said = scene.reasons.filter((reason) => reason.said !== false).map((reason) => ({ name: firstName(nameOf(members, reason.member)), role: roleOf(reason.why) }));
  const narrators = said.filter((member) => member.role === 'narrates').map((member) => fill(words.narrates, { name: member.name }));
  const speakers = scene.talk ? [words.talk] : said.filter((member) => member.role === 'speaks').map((member) => fill(words.speaks, { name: member.name }));
  // Someone the AI found and the author accepted always says so; someone merely there goes unsaid when the two speak to each other.
  const others = said.filter((member) => member.role === 'named' || member.role === 'aided' || (member.role === 'there' && !scene.talk))
    .map((member) => fill(words[QUIET_ROLES[member.role as 'named' | 'there' | 'aided']], { name: member.name }));
  return [...narrators, ...speakers, ...others].join(', ');
}
