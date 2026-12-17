// Phase 22 (C3, 2026-12-10): topics of several hours (src/lib/plan-topics.ts).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { asLines, joinable, lineHours, nextTopic, planCounts, seqRange, shareTopic, topicDesign, topicState, topicsByPeriod, topicsOf } from '../src/lib/plan-topics.ts';

const l = (seq, cont = false, unit_index = 1, period_index = 1) => ({
	id: `l${seq}`, seq, cont, unit_index, period_index, topic: `T${seq}`
});

test('hours 2..N join the topic before them', () => {
	const t = topicsOf([l(3, true), l(1), l(2, true), l(4)]);
	assert.deepEqual(t.map((h) => h.map((x) => x.seq)), [[1, 2, 3], [4]]);
	assert.equal(seqRange(t[0]), '1-3');
	assert.equal(seqRange(t[1]), '4');
});

test('topics are grouped by the period of their first hour', () => {
	const t = topicsOf([l(1), l(2, true, 1, 2), l(3, false, 1, 2)]);
	assert.deepEqual(topicsByPeriod(t).map((g) => [g.period, g.topics.length]), [[1, 1], [2, 1]]);
});

test('a topic joins the one before within the dział, four hours at most', () => {
	assert.equal(joinable(undefined, [l(1)]), false);
	assert.equal(joinable([l(1)], [l(2, false, 2)]), false, 'another dział');
	assert.equal(joinable([l(1), l(2), l(3)], [l(4)]), true);
	assert.equal(joinable([l(1), l(2), l(3)], [l(4), l(5)]), false);
});

test('renaming one hour renames its topic', () => {
	const lessons = [l(1), l(2, true), l(3)];
	const out = shareTopic(lessons, { ...lessons[1], topic: 'Nowy' });
	assert.deepEqual(out.map((x) => x.topic), ['Nowy', 'Nowy', 'T3']);
});

test('the import check list writes and reads "Temat (2 godz.)" (C4)', () => {
	const lines = asLines([{ topic: 'Czym są dane?', hours: 2 }, { topic: 'Ankieta', hours: 1 }]);
	assert.equal(lines, 'Czym są dane? (2 godz.)\nAnkieta');
	assert.deepEqual(lines.split('\n').map(lineHours), [2, 1]);
	assert.equal(lineHours('Projekt (3 h) '), 3);
	assert.equal(lineHours('Lekcja 2'), 1);
});

test('the next topic to prepare and the counters (C5)', () => {
	const L = (seq, extra = {}) => ({ id: `l${seq}`, seq, date: null, status: 'planned', cont: false, ...extra });
	const lessons = [L(1), L(2, { cont: true }), L(3), L(4), L(5, { status: 'done' })];
	const topics = topicsOf(lessons);
	assert.deepEqual(topics.map((h) => h.map((l) => l.seq)), [[1, 2], [3], [4], [5]]);
	// Nothing prepared: the first topic; a design of its second hour counts for the topic.
	assert.deepEqual(nextTopic(topics, {}, '2026-12-10').map((l) => l.seq), [1, 2]);
	const designs = { l2: { lesson_id: 'l2', design_id: 'd1', ready: true }, l3: { lesson_id: 'l3', design_id: 'd2', ready: false } };
	assert.equal(topicDesign(topics[0], designs).design_id, 'd1');
	// Topic 1-2 ready, 3 only started: 3 is next. Taught topics are skipped.
	assert.deepEqual(nextTopic(topics, designs, '2026-12-10').map((l) => l.seq), [3]);
	assert.deepEqual(planCounts(topics, designs), { topics: 4, ready: 1, hours: 5, shared: 0 });
	const all = { ...designs, l3: { ...designs.l3, ready: true }, l4: { lesson_id: 'l4', design_id: 'd3', ready: true } };
	assert.equal(nextTopic(topics, all, '2026-12-10'), null, 'lesson 5 was taught');
	// With dates: topics already over are not offered.
	const dated = topicsOf([L(1, { date: '2026-12-01' }), L(2, { date: '2026-12-15' })]);
	assert.deepEqual(nextTopic(dated, {}, '2026-12-10').map((l) => l.seq), [2]);
	assert.deepEqual(nextTopic(dated, {}, '2026-12-01').map((l) => l.seq), [1], 'today is not over');
});

test('"Udostępniona" only with the pupils\' module (D3)', () => {
	const ready = { lesson_id: 'l1', design_id: 'd1', ready: true };
	const shared = { ...ready, shared: true };
	assert.equal(topicState(null, true), 'todo');
	assert.equal(topicState({ ...ready, ready: false }, true), 'todo');
	assert.equal(topicState(ready, false), 'ready');
	assert.equal(topicState(shared, false), 'ready', 'the module is off: no "Udostępniona"');
	assert.equal(topicState(shared, true), 'shared');
	const topics = topicsOf([l(1), l(2)]);
	assert.equal(planCounts(topics, { l1: shared, l2: ready }).shared, 1);
	assert.equal(topicDesign(topics[0], { l1: shared }).design_id, 'd1');
});
