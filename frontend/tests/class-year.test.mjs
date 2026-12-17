// Phase 24 D (2026-12-11): the next school year and the archive (src/lib/class-year.ts, studio-home.ts).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { nextSchoolYear, splitArchived } from '../src/lib/class-year.ts';
import { groupByClass } from '../src/lib/studio-home.ts';

test('the next school year', () => {
	assert.equal(nextSchoolYear('2026/2027'), '2027/2028');
	assert.equal(nextSchoolYear('2026'), null);
	assert.equal(nextSchoolYear('2026/2028'), null);
});

test('archived classes go under "Archiwum"', () => {
	const { active, archived } = splitArchived([{ id: 'a' }, { id: 'b', archived: true }, { id: 'c', archived: false }]);
	assert.deepEqual(active.map((c) => c.id), ['a', 'c']);
	assert.deepEqual(archived.map((c) => c.id), ['b']);
});

test('the studio home shows no group for an archived class, nor its lessons as quick ones', () => {
	const designs = [
		{ id: 'd1', class_id: 'old', updated_at: '2026-10-02' },
		{ id: 'd2', class_id: 'new', updated_at: '2026-10-01' },
		{ id: 'd3', class_id: null, updated_at: '2026-10-03' }
	];
	const classes = [
		{ id: 'old', name: '4A', subject: 'polski', archived: true },
		{ id: 'new', name: '4A', subject: 'polski' }
	];
	const groups = groupByClass(designs, classes);
	assert.deepEqual(groups.map((g) => g.classId), ['new', null]);
	assert.deepEqual(groups[1].recent.map((d) => d.id), ['d3']);
});

test('two classes of the same name show their school years', async () => {
	const { className } = await import('../src/lib/studio-home.ts');
	const all = [
		{ name: '4A', school_year: '2026/2027' },
		{ name: '4A', school_year: '2027/2028' },
		{ name: '2HR', school_year: '2026/2027' }
	];
	assert.deepEqual(all.map((c) => className(c, all)), ['4A (2026/2027)', '4A (2027/2028)', '2HR']);
	const groups = groupByClass([], [
		{ id: 'a', ...all[0], subject: 'polski' },
		{ id: 'b', ...all[1], subject: 'polski' },
		{ id: 'c', name: '4A', school_year: '2025/2026', subject: 'polski', archived: true }
	]);
	assert.deepEqual(groups.map((g) => g.name).sort(), ['4A (2026/2027)', '4A (2027/2028)']);
});

test('Phase 24 E: the class list groups by school only when there is more than one', async () => {
	const { groupBySchool } = await import('../src/lib/class-year.ts');
	assert.equal(groupBySchool([{ id: 'a' }, { id: 'b', school_name: null }]).length, 1);
	const g = groupBySchool([
		{ id: 'a', school_name: 'Liceum nr 1' },
		{ id: 'b' },
		{ id: 'c', school_name: ' Liceum nr 1 ' },
		{ id: 'd', school_name: 'Technikum nr 2' }
	]);
	assert.deepEqual(g.map((x) => [x.school, x.items.map((i) => i.id)]), [
		['Liceum nr 1', ['a', 'c']],
		['Technikum nr 2', ['d']],
		[null, ['b']]
	]);
});
