// Unit tests for src/lib/payer.ts (Phase 22, B7: the cost tick with a paid API key).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { payer } from '../src/lib/payer.ts';

const own = { provider: 'anthropic', model: '', key_hint: '…abcd' };

test('no tick for Bielik or the teacher’s own chat', () => {
	assert.equal(payer({ effective: 'local', own: null }), null);
	assert.equal(payer({ effective: 'chat', own: { ...own, provider: 'chat' } }), null);
});

test('the teacher’s own key or the school’s key', () => {
	assert.equal(payer({ effective: 'anthropic', own }), 'own');
	assert.equal(payer({ effective: 'openai', own: null }), 'school');
	assert.equal(payer({ effective: 'gemini', own: null }), 'school');
});
