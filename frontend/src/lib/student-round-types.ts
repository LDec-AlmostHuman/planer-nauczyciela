// API types for Phase 11 - "Zaprojektujmy z uczniami" (CR-04): the anonymous student round.
// COMPLIANCE-REVIEW: CR-04 - students answer without accounts; only the summary reaches the AI.

/** "What helps you learn" answers students may tick. */
export type PreferenceCode =
	| 'examples'
	| 'discussion'
	| 'group_work'
	| 'visuals'
	| 'practice_tasks'
	| 'short_explanations'
	| 'own_pace'
	| 'real_life';

export interface OptionCount {
	label: string;
	count: number;
}

export interface PreferenceCount {
	code: string;
	count: number;
}

/** One free-text question or example from a student; hidden ones never reach the AI. */
export interface RoundQuestion {
	/** Response id, used to hide or show the entry. */
	id: string;
	text: string;
	hidden: boolean;
}

/** The round of a design in status `collecting` (and after it closed). */
export interface Round {
	token: string;
	/** Public page path, e.g. `/u/{token}` (without the base prefix). */
	path: string;
	question: string;
	options: string[];
	ask_preferences: boolean;
	closes_at: string;
	closed: boolean;
	responses: number;
	summary: {
		questions: RoundQuestion[];
		options: OptionCount[];
		preferences: PreferenceCount[];
	};
}

/** Round settings sent on create (`round` in POST /api/studio/designs) and on edit (PUT .../round). */
export interface RoundInput {
	question: string;
	options: string[];
	ask_preferences: boolean;
	closes_in_days: number;
}

/** Summary stored in the design input after "Utwórz propozycję z odpowiedzi uczniów". */
export interface StudentInput {
	questions: string[];
	options: OptionCount[];
	preferences: PreferenceCount[];
	responses: number;
}

/** GET /api/public/round/{token} - what a student sees (no teacher or class data). */
export interface PublicRound {
	topic: string;
	subject: string;
	/** Phase 21: the teacher's own name of the class's subject. */
	subject_name?: string | null;
	question: string;
	options: string[];
	ask_preferences: boolean;
	closed: boolean;
}

/** POST /api/public/round/{token}. */
export interface PublicAnswer {
	question?: string;
	choices: number[];
	preferences: string[];
}
