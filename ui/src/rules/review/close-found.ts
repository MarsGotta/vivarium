import { discoveries as copy } from '../../copy/discoveries';
import { es, fill } from '../../copy/es';
import type { CloseProposal, Discoveries, FoundOut } from '../../engine/bindings';
import { READER } from '../story/discoveries';

/** What the author leaves in a discovery the close proposes: who, whether it is found out or suspected, and where. */
export interface Left {
  readonly who: string;
  readonly knows: boolean;
  readonly part: string;
  /** Whether that part comes after the one closing, so that it is still to happen. */
  readonly later: boolean;
}

/** The proposal as it came, said the way her changes are. */
export function proposed(found: FoundOut, read: Discoveries, branch: string): Left {
  const who = found.name === null ? READER : (read.people.find((one) => one.name === found.name)?.id ?? '');
  return { who, knows: found.knows, part: branch, later: false };
}

/** The same with another part, told whether it comes after the closing one. */
export function inPart(left: Left, read: Discoveries, closing: string, at: number): Left {
  const part = read.parts[at]?.id ?? left.part;
  return { ...left, part, later: at > read.parts.findIndex((one) => one.id === closing) };
}

export function parsed(written: string | null | undefined): Left | null {
  return written ? (JSON.parse(written) as Left) : null;
}

/** Who the card says finds it out, with her changes. */
function whom(found: FoundOut, read: Discoveries | null, left: Left | null): string {
  if (left?.who === READER) return copy.reader;
  return read?.people.find((one) => one.id === left?.who)?.name ?? found.name ?? copy.reader;
}

/** «La llave · Descubrimientos», who and since where, and the sentence of the part that shows it. */
export function heading(proposal: CloseProposal, read: Discoveries | null, left: Left | null, label: (part?: string) => string) {
  const { found, title, quote } = proposal;
  if (!found) return null;
  const words = (left?.knows ?? found.knows) ? copy.knowsSince : copy.suspectsSince;
  return {
    head: `${title ?? ''}${es.titleBar.crumbSeparator}${copy.title}`,
    who: whom(found, read, left),
    since: fill(words, { part: label(left?.part) }),
    quote,
  };
}
