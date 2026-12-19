// Lets a test import the UI's framework-free TypeScript rules as they are: Node strips the types, and this hook adds the
// ".ts" the product's own imports leave out (`from './mention-groups'`). Import it before the modules it opens.
import { register } from 'node:module';

register(
  'data:text/javascript,' +
    encodeURIComponent(`
export async function resolve(specifier, context, next) {
  try {
    return await next(specifier, context);
  } catch (error) {
    if (specifier.startsWith('.') && error && error.code === 'ERR_MODULE_NOT_FOUND') return next(specifier + '.ts', context);
    throw error;
  }
}`),
);
