// 2026-12-11: unit materials in the teacher's own chat - one prompt only for działy of one kind
// (src/lib/plan-chat-kinds.ts, the server's `routes/plan_chat.rs`).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { codeJob, packKind, packable } from '../src/lib/plan-chat-kinds.ts';

const job = (stage, unit_index) => ({ stage, unit_index });

test('several działy of one kind go in one prompt, the outline and mixed kinds alone', () => {
	assert.equal(packable([job('lessons', 1), job('lessons', 2)]), true);
	assert.equal(packable([job('fill', 1), job('lessons', 2)]), true);
	assert.equal(packable([job('materials', 1), job('materials', 2)]), true);
	assert.equal(packable([job('materials', 1), job('lessons', 2)]), false);
	assert.equal(packable([job('outline', null), job('lessons', 2)]), false);
	assert.equal(packable([job('materials', 1)]), false);
	assert.equal(packable([]), false);
	assert.equal(packKind(job('outline', null)), null);
});

test('the answer\'s fields name their jobs', () => {
	assert.deepEqual(codeJob('dzial_3'), job('lessons', 3));
	assert.deepEqual(codeJob('materialy_12'), job('materials', 12));
	assert.deepEqual(codeJob('outline'), job('outline', null));
});

// Phase 25 B6 (2026-12-12): the requirements of a plan moved onto the new podstawa.
test('the requirements of several działy share their own prompt', () => {
	assert.equal(packable([job('requirements', 1), job('requirements', 3)]), true);
	assert.equal(packable([job('requirements', 1), job('lessons', 2)]), false);
	assert.equal(packKind(job('requirements', 2)), 'requirements');
	assert.deepEqual(codeJob('wymagania_3'), job('requirements', 3));
});
