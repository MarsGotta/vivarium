// Plain TypeScript, no framework: the words of the macOS menu that name a level, made from the open work's own types.
import { bookCopy } from '../../copy/book';
import { agree, es, fill } from '../../copy/es';
import type { TypeInfo } from '../../engine/bindings';
import { lowerFirst } from '../phrases';

/** The level the work writes and reads aloud, chosen as the engine chooses it: a numbered one before one without a number. */
function writtenLevel(types: readonly TypeInfo[]): TypeInfo | undefined {
  const published = types.filter((type) => type.publishable);
  return published.find((type) => type.numbering !== 'none') ?? published[0];
}

/**
 * Every item of the menu whose words depend on the work, by action id. A work that comes out together is approved where one in
 * installments is marked as published (P23), so that item reads «Aprobar el tema», as its button does.
 */
export function menuWords(types: readonly TypeInfo[], together: boolean): Record<string, string> {
  const level = writtenLevel(types);
  const published = `${agree(es.norm.mark, level?.gender ?? 'feminine')}…`;
  if (!level) return { listen: es.listen.menu, publish: published };
  const noun = level.noun;
  const listen = fill(es.listen.menuOne, { article: agree(es.listen.menuArticle, level.gender), noun });
  const approve = fill(bookCopy.approve, { article: lowerFirst(agree(es.outside.article, level.gender)), noun });
  return { listen, publish: together ? approve : published };
}
