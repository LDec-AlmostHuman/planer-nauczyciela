// Phase 12 - grading (CR-02): editable drafts of an assessment and of its entries.
// A row without an entry starts as `not_graded`; empty values stay null and are never sent as 0.
import { today } from './grading';
import type { Assessment, AssessmentInput, Entry, EntryState } from './grading-types';
import type { Student } from './roster-types';

export interface AssessmentDraft extends Omit<AssessmentInput, 'max_points' | 'levels'> {
	max_points: number | null;
	levels: string[];
}

export function newAssessmentDraft(): AssessmentDraft {
	return {
		title: '',
		date: today(),
		category: 'kartkowka',
		area: 'knowledge',
		kind: 'points',
		max_points: null,
		levels: [],
		weight: 1,
		design_id: null
	};
}

export function assessmentDraft(a: Assessment): AssessmentDraft {
	return {
		title: a.title,
		date: a.date,
		category: a.category,
		area: a.area,
		kind: a.kind,
		max_points: a.max_points ?? null,
		levels: [...(a.levels ?? [])],
		weight: a.weight,
		design_id: a.design_id ?? null
	};
}

/** Levels as entered: trimmed, empty lines dropped. */
export function cleanLevels(levels: string[]): string[] {
	return levels.map((l) => l.trim()).filter(Boolean);
}

/** True when the draft has what its kind needs (the backend checks again). */
export function draftReady(d: AssessmentDraft): boolean {
	if (!d.title.trim() || !d.date || !(d.weight >= 1 && d.weight <= 5)) return false;
	if (d.kind === 'points') return d.max_points != null && d.max_points > 0;
	if (d.kind === 'criterion') {
		const n = cleanLevels(d.levels).length;
		return n >= 2 && n <= 10;
	}
	return true;
}

/** Body of POST/PUT: only the fields of the chosen kind. */
export function toAssessmentInput(d: AssessmentDraft): AssessmentInput {
	return {
		title: d.title.trim(),
		date: d.date,
		category: d.category,
		area: d.area,
		kind: d.kind,
		max_points: d.kind === 'points' ? d.max_points : null,
		levels: d.kind === 'criterion' ? cleanLevels(d.levels) : [],
		weight: Math.round(d.weight),
		design_id: d.design_id ?? null
	};
}

/** One row of the entry grid while editing. */
export interface EntryDraft {
	student_id: string;
	entryState: EntryState;
	points: number | null;
	/** Criterion level, 1-based (level n is `levels[n - 1]`). */
	level: number | null;
	grade: string;
	comment: string;
	percent: number | null;
	result: string | null;
}

/** Grid rows for the students; students without an entry start as `not_graded`. */
export function entryDrafts(a: Assessment, students: Student[]): EntryDraft[] {
	return students.map((s) => {
		const e = a.entries.find((x) => x.student_id === s.id);
		return {
			student_id: s.id,
			entryState: e?.state ?? 'not_graded',
			points: e?.points ?? null,
			level: e?.level ?? null,
			grade: e?.grade ?? '',
			comment: e?.comment ?? '',
			percent: e?.percent ?? null,
			result: e?.result ?? null
		};
	});
}

/** True when a row in the `value` state has no value for the assessment's kind. */
export function valueMissing(a: Assessment, d: EntryDraft): boolean {
	if (d.entryState !== 'value') return false;
	if (a.kind === 'points') return d.points == null || Number.isNaN(d.points);
	if (a.kind === 'criterion') return d.level == null;
	return !d.grade;
}

/** Entries as the backend expects them: values only in the `value` state. */
export function toEntries(a: Assessment, rows: EntryDraft[]): Entry[] {
	return rows.map((d) => {
		const e: Entry = { student_id: d.student_id, state: d.entryState };
		if (d.entryState === 'value') {
			if (a.kind === 'points') e.points = d.points;
			else if (a.kind === 'criterion') e.level = d.level;
			else e.grade = d.grade;
		}
		if (d.comment.trim()) e.comment = d.comment.trim();
		return e;
	});
}
