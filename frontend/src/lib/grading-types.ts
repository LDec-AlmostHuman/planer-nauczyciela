// Phase 12 - grading (CR-02) API types, mirroring the Rust structs.
// COMPLIANCE-REVIEW: CR-02 - no AI anywhere in grading; missing data is a state, never 0.

export type Rounding = 'none' | 'one_decimal' | 'integer';

/** One interval of the scale: from `from` % up to below the next `from` (the last up to 100). */
export interface Threshold {
	from: number;
	label: string;
	value: number;
}

export interface Scale {
	id: string;
	name: string;
	rounding: Rounding;
	thresholds: Threshold[];
}

/** Body of PUT /api/grading/scale; templates from GET /api/grading/templates have the same shape. */
export interface ScaleInput {
	name: string;
	rounding: Rounding;
	thresholds: Threshold[];
}

export type Category = 'sprawdzian' | 'kartkowka' | 'odpowiedz' | 'praca_domowa' | 'projekt' | 'aktywnosc' | 'inne';
export type Area = 'knowledge' | 'participation';
export type AssessmentKind = 'points' | 'criterion' | 'grade';
export type EntryState = 'value' | 'not_graded' | 'absent' | 'not_applicable';

export interface Entry {
	student_id: string;
	state: EntryState;
	points?: number | null;
	level?: number | null;
	grade?: string | null;
	comment?: string | null;
	/** Computed by the backend for `points` entries with a value. */
	percent?: number | null;
	/** Grade label from the scale (points, grade) or the level text (criterion). */
	result?: string | null;
}

export interface Assessment {
	id: string;
	class_id: string;
	title: string;
	date: string;
	category: Category;
	area: Area;
	kind: AssessmentKind;
	max_points?: number | null;
	levels?: string[];
	weight: number;
	design_id?: string | null;
	entries: Entry[];
}

/** Body of POST /api/classes/{id}/assessments and PUT /api/assessments/{aid}. */
export type AssessmentInput = Omit<Assessment, 'id' | 'class_id' | 'entries'>;

export interface ParticipationItem {
	assessment_id: string;
	title: string;
	level?: number | null;
	grade?: string | null;
	state: EntryState;
}

/** GET /api/classes/{id}/grades. */
export interface GradesSummary {
	students: {
		id: string;
		name: string;
		knowledge: { average: number | null; graded: number; missing: number };
		participation: ParticipationItem[];
	}[];
	assessments: Assessment[];
}
