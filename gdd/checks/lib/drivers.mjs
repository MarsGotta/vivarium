// The judges' drivers, resolved from the tools pinned in gdd/checks/package.json, so that the
// sealed tests under tests/whole/ never depend on the product's own node_modules.
export { remote } from 'webdriverio';
export { webkit } from 'playwright';
