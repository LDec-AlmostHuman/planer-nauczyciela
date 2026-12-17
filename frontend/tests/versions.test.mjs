// Phase 23 Stage 3, step A3: how the teacher reads the pupils' versions.
import assert from 'node:assert/strict';
import { test } from 'node:test';

test('a finished version is to approve until it is approved', async () => {
	const { rowState, inState, countParts } = await import('../src/lib/versions.ts');
	const v = (status, approved_at = null) => ({ status, approved_at });
	assert.equal(rowState(null), 'none');
	assert.equal(rowState(v('running')), 'running');
	assert.equal(rowState(v('done')), 'ready');
	assert.equal(rowState(v('done', '2026-12-12T10:00:00Z')), 'approved');
	const list = [{ number: 1, version: null }, { number: 2, version: v('done') }, { number: 3, version: v('failed') }];
	assert.deepEqual(inState(list, 'none', 'failed').map((p) => p.number), [1, 3]);
	assert.deepEqual(countParts({ pupils: 3, working: 0, chat: 0, ready: 2, approved: 0, todo: 1 }), [['Ready', 2], ['Todo', 1]]);
});
