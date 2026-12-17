// Phase 23 Stage 1: the rules of the pupils' pages (src/lib/pupil-class.ts) - the same code
// rules as the server's `domain::studio::pupil`.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { CHECK_TAB, classLink, dayOf, endOfDay, lessonTabs, normalizeCode, parsePrefs } from '../src/lib/pupil-class.ts';

test('a class code is typed in any case, with or without the dash', () => {
	assert.equal(normalizeCode('abcd-efgh'), 'ABCD-EFGH');
	assert.equal(normalizeCode(' AB CD EF GH '), 'ABCD-EFGH');
	assert.equal(normalizeCode('abcdefgh'), 'ABCD-EFGH');
	assert.equal(normalizeCode('ABCD-EFG'), null);
	assert.equal(normalizeCode('ABCD-EFG0'), null, 'no zero');
	assert.equal(normalizeCode('ABCD-EFGI'), null, 'no I');
	assert.equal(normalizeCode('ABCDEFGHJ'), null);
	assert.equal(normalizeCode('ABCDĘFGH'), null);
});

test('the pupils link uses the kit address in the class network when there is one', () => {
	assert.equal(classLink('', 'https://planer.example.pl', 'ABCD-EFGH'), 'https://planer.example.pl/klasa/ABCD-EFGH');
	assert.equal(classLink('http://192.168.1.20:5190/', 'http://localhost:5190', 'ABCD-EFGH'), 'http://192.168.1.20:5190/klasa/ABCD-EFGH');
	assert.equal(classLink('', 'https://x.github.io/planer-nauczyciela', 'ABCD-EFGH'), 'https://x.github.io/planer-nauczyciela/klasa/ABCD-EFGH');
});

test('the learning choice is read safely and only as yes or no', () => {
	const none = { plain: false, steps: false, large: false, focus: false };
	assert.deepEqual(parsePrefs(null), none);
	assert.deepEqual(parsePrefs('nie json'), none);
	assert.deepEqual(parsePrefs('[1]'), none);
	assert.deepEqual(parsePrefs('{"plain":true,"large":"tak","focus":true}'), { ...none, plain: true, focus: true });
});

test('the plain-language version comes first when the pupil chose it', () => {
	const ordered = ['note', 'worksheet', 'exit_ticket'];
	assert.deepEqual(lessonTabs(ordered, true, false, true), ['note', 'worksheet', 'exit_ticket', 'adapted', CHECK_TAB]);
	assert.deepEqual(lessonTabs(ordered, true, true, false), ['adapted', 'note', 'worksheet', 'exit_ticket']);
	assert.deepEqual(lessonTabs(ordered, false, true, false), ordered);
});

test('the expiry is the end of the chosen day in the teacher time, and back', () => {
	const iso = endOfDay('2027-01-31');
	assert.ok(iso);
	assert.equal(dayOf(iso), '2027-01-31');
	const d = new Date(iso);
	assert.equal(d.getHours(), 23);
	assert.equal(d.getMinutes(), 59);
	assert.equal(endOfDay('31.01.2027'), null);
	assert.equal(dayOf(null), '');
});
