import type { programmeScope as source } from '../pl/programmeScope';

type Texts = { [K in keyof typeof source]: string };

/** English - Phase 21: the year plan from the semester, the total hours, the scope and the
 * assumptions (merged into `programme`). */
export const programmeScope: Texts = {
	scopeTitle: 'Create a new plan',
	scopeLead:
		'Give the period, the number of hours and the scope. The assistant proposes units and topics that add up to those hours and, once you accept them, prepares the lessons.',
	semesterLabel: 'Period',
	semester_year: 'Whole school year',
	semester_I: 'Semester I',
	semester_II: 'Semester II',
	semesterRange: '{from} - {to}, lessons in the class calendar: {n}',
	semesterHint: 'Semester I is taken to end on the usual date (1 February, or the start of the winter break if earlier).',
	hoursLabel: 'Total hours',
	hoursHelp: 'At most {max} - the lessons this period has in the class calendar.',
	hoursReserve: 'The remaining lessons ({n}) stay free at the end as a reserve.',
	// Phase 22 (C2): a class without a timetable - the rozkład in hours, as in the pilot teacher's prototype.
	semesterRangeUndated: '{from} - {to}, no timetable in the class calendar',
	hoursHelpUndated:
		'How many hours the subject has in this period. The class has no timetable in its calendar, so the rozkład is in hours, without dates - dates appear once you add the timetable in the class settings.',
	scopeLabel: 'Scope',
	scopePlaceholder: 'e.g. brand communication strategy, market research, campaign planning, reach and cost of advertising',
	assumptionsLabel: 'Additional assumptions',
	assumptionsPlaceholder: 'e.g. preparation for the vocational exam, lots of project work, revision before the end of the semester',
	scopeCreate: 'Create the plan',
	ownPrompt: 'Write the instruction for the assistant yourself',
	backToScope: 'Back to the plan form',
	errInvalidScope: 'Enter the scope (at most 2000 characters); additional assumptions also at most 2000 characters.',
	errInvalidHours: 'The number of hours must be from 1 to the number of lessons in the chosen period.',
	errInvalidSemester: 'Choose the whole year, semester I or semester II.'
};
