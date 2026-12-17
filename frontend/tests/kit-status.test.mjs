// Unit tests for src/lib/kit-status.ts (Phase 15 laptop kit status lights).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { lights, ready } from '../src/lib/kit-status.ts';

const base = { kit: true, db: true, gateway: true, provider: 'openai', model: 'ready', model_name: 'bielik', download: null };
const light = (rows, key) => rows.find((r) => r.key === key);

test('all green when database, gateway and a local model are ready', () => {
	const rows = lights(base);
	assert.equal(rows.length, 5);
	assert.ok(ready(rows));
});

test('model download shows amber with a percent and blocks "offline ready"', () => {
	const rows = lights({ ...base, model: 'down', download: { file: 'm.gguf', done: 45, total: 100 } });
	assert.deepEqual(light(rows, 'model'), { key: 'model', light: 'wait', detail: 'downloading', percent: 45 });
	assert.equal(light(rows, 'offline').light, 'wait');
	assert.equal(ready(rows), false);
});

test('loading and starting model are amber, a missing gateway is red', () => {
	assert.equal(light(lights({ ...base, model: 'loading' }), 'model').detail, 'loading');
	assert.equal(light(lights({ ...base, model: 'down' }), 'model').detail, 'starting');
	const noGw = lights({ ...base, gateway: false, model: 'down' });
	assert.equal(light(noGw, 'gateway').light, 'off');
	assert.equal(light(noGw, 'model').light, 'off');
});

test('no answer from the portal turns every light red', () => {
	assert.ok(lights(null).every((r) => r.light === 'off'));
});

test('a cloud model is never "offline ready"', () => {
	const rows = lights({ ...base, provider: 'anthropic', model: 'remote' });
	assert.equal(light(rows, 'model').light, 'ok');
	assert.equal(light(rows, 'offline').light, 'wait');
});

test('a kit started for Claude / ChatGPT has no offline light and can be all green', () => {
	// Phase 21: otherwise the summary would stay at "Przygotowuję Planer…" for good.
	const rows = lights({ ...base, kit_ai: 'cloud', provider: 'anthropic', model: 'remote' });
	assert.equal(rows.length, 4);
	assert.equal(light(rows, 'offline'), undefined);
	assert.equal(light(rows, 'model').detail, 'cloud');
	assert.ok(ready(rows));
});

test('a kit started for the teacher\'s own chat is green without a model', () => {
	// Phase 22: the gateway only builds the prompts and checks the pasted answers.
	const rows = lights({ ...base, kit_ai: 'chat', provider: 'anthropic', model: 'down' });
	assert.equal(rows.length, 4);
	assert.equal(light(rows, 'model').detail, 'chat');
	assert.ok(ready(rows));
});
