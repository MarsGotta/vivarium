// What the selects and the menu of a conversation offer once each tool has given its list, and before it has.
// The rule is plain TypeScript with no framework, so it is run as it is.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { modelGroups, nameOf, routeEfforts, toolOf, NO_MODELS } = await import('../../../ui/src/rules/team/task-models.ts');

const words = { claude: 'Claude', codex: 'Codex', opus: 'Opus', sonnet: 'Sonnet', haiku: 'Haiku' };
const model = (id, name, earlier = false) => ({ id, name, earlier });
const list = {
  claude: [model('claude-opus-5-5', 'Opus 5.5', true), model('opus', 'Opus 5.6'), model('haiku', 'Haiku 5.5')],
  codex: [model('gpt-6-sol', 'GPT-6-Sol')],
};
const shown = (groups) => groups.map((group) => [group.tool, group.choices.map((choice) => choice.label)]);
const values = (groups) => groups.flatMap((group) => group.choices.map((choice) => choice.value));

test('model-lists · before a list comes, what is offered is what was offered', () => {
  assert.deepEqual(shown(modelGroups(null, true, NO_MODELS, words)), [
    ['claude', ['Claude', 'Opus', 'Sonnet', 'Haiku']],
    ['codex', ['Codex']],
  ]);
  assert.deepEqual(values(modelGroups(null, false, NO_MODELS, words)), ['claude', 'opus', 'sonnet', 'haiku']);
});

test('model-lists · each tool gives its own models by name, the earlier versions after the others', () => {
  assert.deepEqual(shown(modelGroups(null, true, list, words)), [
    ['claude', ['Claude', 'Opus 5.6', 'Haiku 5.5', 'Opus 5.5']],
    ['codex', ['Codex', 'GPT-6-Sol']],
  ]);
  assert.deepEqual(shown(modelGroups(null, false, list, words)).map(([tool]) => tool), ['claude'], 'Codex away hides its group');
});

test('model-lists · a rule goes between a tool\'s present models and its earlier versions, and only there', () => {
  const ruled = (held, from) => modelGroups(held, true, from, words).flatMap((group) => group.choices.filter((choice) => choice.ruled).map((choice) => choice.value));
  assert.deepEqual(ruled(null, list), ['claude-opus-5-5']);
  assert.deepEqual(ruled('claude-old', list), ['claude-opus-5-5'], 'a name no list has is not an earlier version');
  assert.deepEqual(ruled(null, NO_MODELS), []);
  assert.deepEqual(ruled(null, { claude: [model('claude-opus-5-5', 'Opus 5.5', true)], codex: [] }), [], 'nothing present to part from');
});

test('model-lists · a name in the file that no list has stays, under its tool', () => {
  assert.deepEqual(shown(modelGroups('claude-old', false, list, words))[0][1].at(-1), 'claude-old');
  assert.deepEqual(shown(modelGroups('sonnet', false, list, words))[0][1].at(-1), 'Sonnet');
  assert.deepEqual(shown(modelGroups('gpt-5', true, list, words))[1][1], ['Codex', 'GPT-6-Sol', 'gpt-5']);
  assert.deepEqual(shown(modelGroups('gpt-5', false, list, words))[1], ['codex', ['gpt-5']]);
  assert.equal(values(modelGroups('opus', false, list, words)).filter((value) => value === 'opus').length, 1);
});

test('model-lists · a model is called by the tool\'s own name when it is known', () => {
  assert.equal(nameOf('haiku', list, words), 'Haiku 5.5');
  assert.equal(nameOf('haiku', NO_MODELS, words), 'Haiku');
  assert.equal(nameOf('claude-opus-5-5', list, words), 'Opus 5.5');
  assert.equal(nameOf('gpt-6-sol', list, words), 'GPT-6-Sol');
  assert.equal(nameOf('constructor', NO_MODELS, words), 'constructor');
});

test('model-lists · a name belongs to the tool the engine gives it to', () => {
  for (const name of ['claude', 'opus', 'fable', 'claude-opus-5-5', 'opus[1m]', 'us.anthropic.claude-x', 'Sonnet'])
    assert.equal(toolOf(name), 'claude', name);
  for (const name of ['codex', 'gpt-6-sol', 'o4']) assert.equal(toolOf(name), 'codex', name);
});

const route = (model, effort, more = {}) => ({
  task: 'chat', chosen: { model, effort, fallback: [] }, default: { model: null, effort: null, fallback: [] },
  byDefault: 'claude', offers: ['claude', 'codex'], away: false, ...more,
});
const ALL = ['low', 'medium', 'high', 'xhigh', 'max', 'ultra'];
const levelled = {
  claude: [{ ...model('claude-opus-4-6', 'Opus 4.6', true), efforts: ['low', 'medium', 'high', 'max'] }, { ...model('claude-haiku-4-5', 'Haiku 4.5', true), efforts: [] }],
  codex: [{ ...model('gpt-6-sol', 'GPT-6-Sol'), efforts: ALL }],
  claudeOwn: ALL.slice(0, 5),
};

test('model-lists · the effort offers the levels of the model the task runs on, chosen or by default', () => {
  assert.deepEqual(routeEfforts(route('claude-opus-4-6', null), levelled), ['low', 'medium', 'high', 'max']);
  assert.deepEqual(routeEfforts(route(null, null), levelled), ALL.slice(0, 5), 'the tool\'s own choice');
  assert.deepEqual(routeEfforts(route(null, null, { default: { model: 'claude-haiku-4-5', effort: 'low' } }), levelled), [], 'a model with no levels');
  assert.deepEqual(routeEfforts(route('gpt-6-sol', null), levelled), ALL);
  assert.deepEqual(routeEfforts(route('gpt-6-sol', null, { away: true }), levelled), ALL.slice(0, 5), 'Claude runs while Codex is away');
});

test('model-lists · before a list has come, the three levels of always and what the file holds', () => {
  assert.deepEqual(routeEfforts(route(null, null), NO_MODELS), ['low', 'medium', 'high']);
  assert.deepEqual(routeEfforts(route(null, 'ultra'), NO_MODELS), ['low', 'medium', 'high', 'ultra']);
  assert.deepEqual(routeEfforts(route('claude-opus-4-6', 'xhigh'), levelled), ['low', 'medium', 'high', 'xhigh', 'max'], 'a level written by hand stays in sight');
});
