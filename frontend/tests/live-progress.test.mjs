// Unit tests for src/lib/live-progress.ts (2026-11-10: progress and time left instead of a spinner).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { etaWithQueue, share, split } from '../src/lib/live-progress.ts';

const snap = (o) => ({ phase: 'writing', label: null, elapsed_secs: 600, phase_secs: 30, tokens: 1200, tokens_per_sec: 3.5, items_total: 13, item_current: 4, secs_per_item: 100, eta_secs: 950, ...o });

test('duration parts', () => {
	assert.deepEqual(split(3725), { h: 1, m: 2, s: 5 });
	assert.deepEqual(split(-4), { h: 0, m: 0, s: 0 });
});

test('time left adds the queued lessons', () => {
	assert.equal(etaWithQueue(snap(), 0), 950);
	assert.equal(etaWithQueue(snap(), 9), 950 + 900);
	assert.equal(etaWithQueue(snap({ secs_per_item: null }), 9), null);
	assert.equal(etaWithQueue(snap({ eta_secs: null }), 0), null);
	assert.equal(etaWithQueue(null, 3), null);
});

test('bar share by lessons, else by time', () => {
	assert.equal(share(snap()), 3.5 / 13);
	assert.equal(share(snap({ items_total: 0, elapsed_secs: 300, eta_secs: 100 })), 0.75);
	assert.equal(share(null), 0);
});

test('bar share by steps while the requirements are matched', () => {
	// Unit of 7 lessons, judging requirement 28 of 46 (step 28 of 53): not the lessons' share.
	const map = { label: 'requirements_unit', items_total: 7, item_current: 0, step_current: 28, step_total: 53 };
	assert.equal(share(snap(map)), 27.5 / 53);
	assert.equal(share(snap({ ...map, label: 'requirements', item_current: 7, step_current: 50 })), 49.5 / 53);
	// Steps not counted: back to the lessons.
	assert.equal(share(snap({ label: 'requirements', step_total: 0 })), 3.5 / 13);
	// No label: lessons, even if an old step count is left in the snapshot.
	assert.equal(share(snap({ step_current: 5, step_total: 9 })), 3.5 / 13);
});

test('a rerun counts only the latest job of every step', async () => {
	const { latestJobs } = await import('../src/lib/programme.ts');
	const j = (id, stage, unit, status) => ({ id, stage, unit_index: unit, status, error: status === 'failed' ? 'x' : null });
	const jobs = [j(1, 'fill', 1, 'failed'), j(2, 'fill', 2, 'failed'), j(3, 'fill', 1, 'running'), j(4, 'fill', 2, 'queued')];
	assert.deepEqual(latestJobs(jobs).map((x) => x.id), [3, 4]);
});
