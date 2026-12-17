// Phase 23 Stage 3, step A4: how the page reads a pupil's report.
import assert from 'node:assert/strict';
import { test } from 'node:test';

test('time is added up by week, with the empty weeks between', async () => {
	const { weekOf, weeks } = await import('../src/lib/report.ts');
	assert.equal(weekOf('2026-12-12'), '2026-12-07');
	assert.equal(weekOf('2026-12-07'), '2026-12-07');
	assert.equal(weekOf('2026-03-29'), '2026-03-23', 'the night the clocks change');
	assert.deepEqual(weeks([]), []);
	const time = [
		{ day: '2026-11-18', seconds: 60 },
		{ day: '2026-12-01', seconds: 100 },
		{ day: '2026-12-06', seconds: 20 }
	];
	assert.deepEqual(weeks(time), [
		{ week: '2026-11-16', seconds: 60 },
		{ week: '2026-11-23', seconds: 0 },
		{ week: '2026-11-30', seconds: 120 }
	]);
	assert.deepEqual(weeks(time, 1), [{ week: '2026-11-30', seconds: 120 }]);
});

test('only graded works are in the results', async () => {
	const { scored, lessonSeconds, minutes } = await import('../src/lib/report.ts');
	const works = [
		{ title: 'a', points: 4, max: 10, graded: true },
		{ title: 'b', points: null, max: 10, graded: false },
		{ title: 'c', points: 0, max: 0, graded: true },
		{ title: 'd', points: 3, max: 10, graded: false }
	];
	assert.deepEqual(scored(works).map((w) => [w.title, w.percent]), [['a', 40]]);
	assert.equal(lessonSeconds({ parts: [{ seconds: 40 }, { seconds: 50 }] }), 90);
	assert.equal(minutes(89), 1);
});
