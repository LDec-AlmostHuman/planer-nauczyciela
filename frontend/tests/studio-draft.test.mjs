// Phase 27: "Nowa lekcja" keeps what was typed (src/lib/studio-draft.ts).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { dropDraft, keepDraft, merge, readDraft, shouldRestore } from '../src/lib/studio-draft.ts';

/** A sessionStorage: its keys are own properties, as in a browser. */
function storage() {
	const s = {};
	const hide = (name, value) => Object.defineProperty(s, name, { value, enumerable: false });
	hide('getItem', (k) => (Object.hasOwn(s, k) ? s[k] : null));
	hide('setItem', (k, v) => void (s[k] = String(v)));
	hide('removeItem', (k) => void delete s[k]);
	return s;
}
const fresh = () => ({ class_id: '', topic: '', source_ids: [], students_count: null, culture: false });

test('the draft comes back to its own user and goes on logout', () => {
	const s = storage();
	const draft = { ...fresh(), topic: 'Bazy danych', source_ids: ['a'], students_count: 24 };
	keepDraft(s, 'u1', { draft, lastDefault: 'Co?', created: '' });
	assert.deepEqual(readDraft(s, 'u1', fresh()), { draft, lastDefault: 'Co?', created: '' });
	assert.equal(readDraft(s, 'u2', fresh()), null);
	s.other = '1';
	dropDraft(s);
	assert.equal(readDraft(s, 'u1', fresh()), null);
	assert.equal(s.other, '1');
});

test('a draft of another build or a broken one brings nothing unknown', () => {
	assert.deepEqual(merge(fresh(), { topic: 7, source_ids: 'x', old: true, culture: true }), { ...fresh(), culture: true });
	const s = storage();
	s.setItem('planer.nowa-lekcja.u1', '{');
	assert.equal(readDraft(s, 'u1', fresh()), null);
});

test('an unfinished draft returns; a finished one only on the way back', () => {
	const open = { created: '', draft: { class_id: 'c1' } };
	const made = { created: 'd1', draft: { class_id: 'c1' } };
	assert.ok(shouldRestore(open, false, null));
	assert.ok(shouldRestore(open, false, 'c1'));
	assert.ok(!shouldRestore(open, false, 'c2'));
	assert.ok(!shouldRestore(made, false, null));
	assert.ok(shouldRestore(made, true, null));
});
