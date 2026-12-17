// Unit tests for src/lib/studio-home.ts (Phase 16: studio home grouped by class with an archive).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { groupByClass, RECENT } from '../src/lib/studio-home.ts';

const d = (id, class_id, day) => ({ id, topic: `T${id}`, class_id, status: 'proposed', updated_at: `2026-11-${String(day).padStart(2, '0')}T10:00:00Z` });
const classes = [
	{ id: 'a', name: '4A', subject: 'polski' },
	{ id: 'b', name: '1B', subject: 'polski' },
	{ id: 'c', name: '2C', subject: 'historia' }
];

test('latest topic per class, newest class first, empty classes kept', () => {
	const g = groupByClass([d(1, 'a', 1), d(2, 'b', 3), d(3, 'a', 2)], classes);
	assert.deepEqual(g.map((x) => x.name), ['1B', '4A', '2C']);
	assert.equal(g[1].latest.id, 3);
	assert.equal(g[2].latest, null);
});

test('older lessons go to the archive', () => {
	const many = Array.from({ length: RECENT + 2 }, (_, i) => d(i, 'a', i + 1));
	const [a] = groupByClass(many, classes);
	assert.equal(a.recent.length, RECENT);
	assert.equal(a.archive.length, 2);
	assert.equal(a.archive[1].id, 0, 'oldest last');
});

test('quick lessons and lessons of unknown classes form the last group', () => {
	const g = groupByClass([d(1, null, 1), d(2, 'gone', 2)], classes);
	const last = g[g.length - 1];
	assert.equal(last.classId, null);
	assert.deepEqual(last.recent.map((x) => x.id), [2, 1]);
});
