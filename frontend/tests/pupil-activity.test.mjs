// Phase 23 Stage 3, step A2: the clock of a part of a lesson (src/lib/pupil-activity.ts).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { IDLE_MS, PartClock } from '../src/lib/pupil-activity.ts';

test('time on screen is counted in whole seconds and the rest is kept', () => {
	const c = new PartClock(1000);
	assert.equal(c.take(1000 + 2600), 2);
	assert.equal(c.take(1000 + 3500), 1, '0.6 s and 0.9 s make one');
	assert.equal(c.take(1000 + 3500), 0);
});

test('a page in the background does not count', () => {
	const c = new PartClock(0);
	c.show(10_000, false);
	c.show(70_000, true);
	assert.equal(c.take(75_000), 15);
	const hidden = new PartClock(0, false);
	assert.equal(hidden.take(60_000), 0);
});

test('a pupil who went away stops the clock until they are back', () => {
	const c = new PartClock(0);
	assert.equal(c.take(IDLE_MS + 60_000), IDLE_MS / 1000);
	assert.equal(c.take(IDLE_MS + 90_000), 0);
	c.touch(IDLE_MS + 100_000);
	assert.equal(c.take(IDLE_MS + 105_000), 5);
});
