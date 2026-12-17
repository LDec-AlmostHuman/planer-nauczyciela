// Phase 23 Stage 2, step H3: the teacher's homework editor helpers (src/lib/homework.ts).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { addTask, defaultWindow, fromLocalInput, homeworkStatus, maxPoints, moveTask, removeTask, suggestedExtra, toLocalInput } from '../src/lib/homework.ts';

test('a homework is a draft until given, then waiting, open and closed', () => {
	const h = { given_at: null, opens_at: '2026-10-01T08:00:00Z', closes_at: '2026-10-01T10:00:00Z' };
	assert.equal(homeworkStatus(h, new Date('2026-10-01T09:00:00Z')), 'draft');
	const g = { ...h, given_at: '2026-09-30T12:00:00Z' };
	assert.equal(homeworkStatus(g, new Date('2026-10-01T07:59:00Z')), 'waiting');
	assert.equal(homeworkStatus(g, new Date('2026-10-01T08:00:00Z')), 'open');
	assert.equal(homeworkStatus(g, new Date('2026-10-01T10:00:00Z')), 'closed');
});

test('the window in local time and back', () => {
	const iso = '2026-10-01T08:05:00.000Z';
	assert.equal(fromLocalInput(toLocalInput(iso)), iso);
	assert.equal(toLocalInput(null), '');
	assert.equal(fromLocalInput(''), null);
	assert.equal(fromLocalInput('nonsense'), null);
	const w = defaultWindow(new Date(2026, 9, 1, 9, 17, 42));
	assert.equal(w.opens, '2026-10-01T09:15');
	assert.equal(w.closes, '2026-10-08T22:00');
});

test('adding, removing and moving tasks keeps each key with its task', () => {
	const v = { name: 'A', tasks: [
		{ n: 1, kind: 'example', text: 'przykład', points: 0 },
		{ n: 2, kind: 'choice', text: 'wybierz', options: ['a', 'b'], points: 1 },
		{ n: 3, kind: 'open', text: 'opisz', points: 3 }
	] };
	const k = { name: 'A', items: [{ n: 1, answer: '', correct: null }, { n: 2, answer: 'b', correct: 1 }, { n: 3, answer: 'opis', correct: null }] };
	assert.equal(maxPoints(v.tasks), 4);
	let [v2, k2] = removeTask(v, k, 2);
	assert.deepEqual(v2.tasks.map((t) => [t.n, t.text]), [[1, 'przykład'], [2, 'opisz']]);
	assert.deepEqual(k2.items.map((i) => [i.n, i.answer]), [[1, ''], [2, 'opis']]);
	[v2, k2] = moveTask(v, k, 3, -1);
	assert.deepEqual(v2.tasks.map((t) => t.text), ['przykład', 'opisz', 'wybierz']);
	assert.deepEqual(k2.items.map((i) => [i.n, i.answer, i.correct]), [[1, '', null], [2, 'opis', null], [3, 'b', 1]]);
	assert.deepEqual(moveTask(v, k, 1, -1), [v, k]);
	[v2, k2] = addTask(v, k);
	assert.deepEqual([v2.tasks.at(-1).n, v2.tasks.at(-1).kind, k2.items.at(-1).n], [4, 'open', 4]);
});

test('the pupil’s clock and the tasks left without an answer', async () => {
	const { fmtLeft, showClock, unanswered } = await import('../src/lib/homework.ts');
	assert.equal(fmtLeft(245), '4:05');
	assert.equal(fmtLeft(3723), '1:02:03');
	assert.equal(fmtLeft(-5), '0:00');
	assert.equal(showClock(30, 1700), true);
	assert.equal(showClock(null, 7000), true);
	assert.equal(showClock(null, 3 * 86400), false);
	assert.equal(showClock(30, null), false);
	const tasks = [
		{ n: 1, kind: 'example', text: '', points: 0 },
		{ n: 2, kind: 'choice', text: '', options: ['a', 'b'], points: 1 },
		{ n: 3, kind: 'open', text: '', points: 1 },
		{ n: 4, kind: 'calc', text: '', points: 1 }
	];
	assert.deepEqual(unanswered(tasks, { 2: 0, 3: '  ' }), [3, 4]);
	assert.deepEqual(unanswered(tasks, { 2: 1, 3: 'tak', 4: '5' }), []);
});

test('the review: answers and keys as text, the form to start from, points and the mark', async () => {
	const { answerText, keyText, gradeFor, formFrom, taskPoints, formTotal, ungraded } = await import('../src/lib/homework.ts');
	const choice = { n: 1, kind: 'choice', text: '', options: ['Mickiewicz', 'Słowacki'], points: 1 };
	const open = { n: 2, kind: 'open', text: '', points: 3 };
	const example = { n: 3, kind: 'example', text: '', points: 0 };
	assert.equal(answerText(choice, 1), 'b) Słowacki');
	assert.equal(answerText(choice, 7), '');
	assert.equal(answerText(open, '  Do Litwy. '), 'Do Litwy.');
	assert.equal(answerText(open, undefined), '');
	assert.equal(keyText(choice, { n: 1, answer: 'a', correct: 0 }), 'a) Mickiewicz');
	assert.equal(keyText(open, { n: 2, answer: ' Tęsknota. ', correct: null }), 'Tęsknota.');
	const scale = [
		{ grade: 'bardzo dobry (5)', from_percent: 90 },
		{ grade: 'dobry (4)', from_percent: 75 },
		{ grade: 'dopuszczający (2)', from_percent: 40 }
	];
	assert.equal(gradeFor(scale, 3, 4), 'dobry (4)');
	assert.equal(gradeFor(scale, 1, 4), null);
	assert.equal(gradeFor([], 4, 4), null);
	const row = {
		checked: [{ n: 1, right: false, points: 0 }, { n: 2, right: null, points: 0 }],
		draft: { feedback: 'Szkic.', mark: null, notes: { 2: 'Rozwiń.' }, points: { 1: 0, 2: 2 }, total: 2 },
		feedback: null,
		mark: null,
		task_notes: null
	};
	assert.equal(formFrom(row).from, 'draft');
	assert.deepEqual(formFrom({ ...row, draft: null }).form, { feedback: '', mark: '', notes: {}, points: {} });
	const saved = formFrom({ ...row, feedback: 'Dobrze.', task_notes: { notes: {}, points: { 2: 3 }, total: 3 } });
	assert.equal(saved.from, 'saved');
	const empty = { feedback: '', mark: '', notes: {}, points: {} };
	const tasks = [choice, open, example];
	assert.equal(taskPoints(1, empty, row.checked), 0);
	assert.equal(taskPoints(2, empty, row.checked), null);
	assert.deepEqual(ungraded(tasks, empty, row.checked), [2]);
	assert.equal(formTotal(tasks, { ...empty, points: { 2: 3 } }, row.checked), 3);
	assert.deepEqual(ungraded(tasks, { ...empty, points: { 2: 3 } }, row.checked), []);
});

test('extra time is half of the limit to the next five minutes', () => {
	assert.deepEqual([45, 60, 10, 125, 1].map(suggestedExtra), [25, 30, 5, 65, 5]);
});
