// Phase 20 (the pilot teacher, 2026-11-18): "Zapisz klasę" names the empty fields instead of a generic error.
// Phase 21 (2026-12-10): the pilot teacher's five fields; name, voivodeship and timetable are optional.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { autoName, cleanClass, guessSubject, missingFields, newClass, roman, toInput } from '../src/lib/classes.ts';

const full = () => ({
	...newClass(),
	name: '2HR', subject: 'marketing_reklama', school_type: 'technikum', grade: 2,
	school_year: '2026/2027', voivodeship: 'mazowieckie',
	calendar: { start: '2026-09-02', end: '2027-06-25', pattern: { type: 'weekly', per_weekday: [0, 0, 3, 0, 0, 0, 0] }, breaks: [] }
});

// Names as in the catalog (with the no-break space the Polish texts use).
const LABELS = {
	polski: 'Język polski', matematyka: 'Matematyka', marketing_reklama: 'Marketing i\u00a0reklama', inny: 'Inny przedmiot'
};

test('a complete class has no missing fields', () => {
	assert.deepEqual(missingFields(full()), []);
});

test('emptied dates and year of study are named; the voivodeship is optional', () => {
	const c = full();
	c.calendar.start = '';
	c.calendar.end = '2027-6-25'; // half-typed date: not a full date
	c.grade = null;
	c.voivodeship = '';
	assert.deepEqual(missingFields(c), ['classes.grade', 'calendar.start', 'calendar.end']);
});

test('a blank new class names what the teacher must fill in - not the name', () => {
	assert.deepEqual(missingFields(newClass()), [
		'classes.subject', 'classes.schoolType', 'classes.schoolYear', 'calendar.start', 'calendar.end'
	]);
});

test('grades read as Roman numerals and an unnamed class is named after grade and profile', () => {
	assert.equal(roman(3), 'III');
	assert.equal(roman(8), 'VIII');
	assert.equal(autoName({ grade: 3, profile: ' technik reklamy ' }), 'III technik reklamy');
	assert.equal(autoName({ grade: 1, profile: '' }), 'I');
	const c = cleanClass({ ...full(), name: '  ', profile: 'technik reklamy', grade: 3, subject_name: '  ' });
	assert.equal(c.name, 'III technik reklamy');
	assert.equal(c.subject_name, undefined);
});

test('a typed subject finds the code the podstawa is looked up by', () => {
	assert.deepEqual(guessSubject('język  POLSKI', 'lo', LABELS), { code: 'polski', exact: true });
	assert.deepEqual(guessSubject('marketing i reklama', 'technikum', LABELS), { code: 'marketing_reklama', exact: true });
	assert.deepEqual(guessSubject('matematyka', 'lo', LABELS), { code: 'matematyka', exact: true });
	// A name containing a catalog subject keeps it.
	assert.deepEqual(guessSubject('Język polski - rozszerzenie', 'lo', LABELS), { code: 'polski', exact: false });
	// the pilot teacher's own vocational subject keeps the vocational podstawa; elsewhere "inny".
	assert.deepEqual(guessSubject('Kampanie reklamowe', 'technikum', LABELS), { code: 'marketing_reklama', exact: false });
	assert.deepEqual(guessSubject('Etyka', 'lo', LABELS), { code: 'inny', exact: false });
	assert.deepEqual(guessSubject('   ', 'lo', LABELS), { code: '', exact: false });
});

// 2026-12-12: the edit form starts from `toInput`; a field missing there is lost on saving.
test('the edit form keeps every field the form edits, the variant and the school too', () => {
	const stored = {
		...full(),
		id: 'c1', teacher_id: 't1', teacher_name: 'T', created_at: '', updated_at: '',
		subject: 'angielski', school_type: 'sp', grade: 5, variant: 'ii1dj', school_name: 'SP nr 3 w Gdyni'
	};
	const input = toInput(stored);
	assert.equal(input.variant, 'ii1dj');
	assert.equal(input.school_name, 'SP nr 3 w Gdyni');
	assert.equal(cleanClass(input).school_name, 'SP nr 3 w Gdyni');
	// Every editable field of the stored class reaches the form.
	for (const k of Object.keys(full())) assert.ok(k in input, k);
	assert.equal(toInput({ ...stored, variant: undefined, school_name: null }).variant, null);
});
