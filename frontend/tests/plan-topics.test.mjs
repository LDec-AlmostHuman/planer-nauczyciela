// Phase 21 (2026-12-10): studio topics from the class's plan, this semester, by dział (src/lib/plan-topics.ts).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { planTopics, semester } from '../src/lib/plan-topics.ts';

const units = [
	{ index: 0, title: 'Strategia komunikacji marki' },
	{ index: 1, title: 'Badania marketingowe' }
];
const lesson = (seq, date, unit_index, topic) => ({ id: `l${seq}`, seq, date, unit_index, topic });

test('semesters run September-January and February-August', () => {
	assert.equal(semester('2026-09-01'), '2026-1');
	assert.equal(semester('2027-01-29'), '2026-1');
	assert.equal(semester('2027-02-01'), '2026-2');
	assert.equal(semester('2027-06-25'), '2026-2');
});

test('this semester\'s topics, numbered and grouped by dział; empty topics left out', () => {
	const lessons = [
		lesson(3, '2026-10-07', 1, 'Ankieta jako narzędzie badawcze'),
		lesson(1, '2026-09-02', 0, 'Czym jest marka?'),
		lesson(2, '2026-09-09', 0, ' Pozycjonowanie marki '),
		lesson(4, '2026-10-14', 1, ''),
		lesson(5, '2027-02-10', 1, 'Raport z badań')
	];
	assert.deepEqual(planTopics(units, lessons, '2026-12-10'), [
		{ unit: 'Strategia komunikacji marki', lessons: [
			{ id: 'l1', label: '1. Czym jest marka?', topic: 'Czym jest marka?', hours: 1 },
			{ id: 'l2', label: '2. Pozycjonowanie marki', topic: 'Pozycjonowanie marki', hours: 1 }
		] },
		{ unit: 'Badania marketingowe', lessons: [
			{ id: 'l3', label: '3. Ankieta jako narzędzie badawcze', topic: 'Ankieta jako narzędzie badawcze', hours: 1 }
		] }
	]);
	assert.deepEqual(planTopics(units, lessons, '2027-03-01').map((g) => g.lessons.map((l) => l.id)), [['l5']]);
});

test('a plan with nothing in this semester offers all its topics', () => {
	const lessons = [lesson(1, '2027-09-02', 0, 'Czym jest marka?')];
	assert.equal(planTopics(units, lessons, '2027-07-15')[0].lessons.length, 1);
	assert.deepEqual(planTopics(units, [], '2027-07-15'), []);
});

test('a topic of two hours is one entry, numbered by its hours (Phase 22, C3)', () => {
	const two = [
		lesson(1, '2026-09-02', 0, 'Czym jest marka?'),
		{ ...lesson(2, '2026-09-04', 0, 'Czym jest marka?'), cont: true },
		lesson(3, '2026-09-09', 0, 'Pozycjonowanie marki')
	];
	assert.deepEqual(planTopics(units, two, '2026-12-10')[0].lessons, [
		{ id: 'l1', label: '1-2. Czym jest marka?', topic: 'Czym jest marka?', hours: 2 },
		{ id: 'l3', label: '3. Pozycjonowanie marki', topic: 'Pozycjonowanie marki', hours: 1 }
	]);
});
