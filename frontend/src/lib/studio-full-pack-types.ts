// Phase 22 (the pilot teacher's prototype, its "Pakiet lekcji"): content shapes of the examples
// with a case study, the class-wide adapted version and the review's check question - the same
// as `domain::studio::materials_pack` in the backend. Re-exported by studio-types.ts (the
// Phase 09 checks, impacts and versions are in studio-pack-types.ts).
import type { NoteSection, WorksheetTask } from './studio-content-types';

export interface Example {
	title: string;
	situation: string;
	analysis: string;
	/** What the example shows: the rule or the conclusion. */
	shows: string;
}

export interface CaseStudy {
	title: string;
	description: string;
	/** First row = column names; empty when the description has it all. */
	table?: string[][];
	questions: { text: string; answer: string }[];
}

/** "Przykłady i studium przypadku". */
export interface ExamplesContent {
	title: string;
	examples: Example[];
	case_study: CaseStudy;
}

/** "Wersja dostosowana": the same goals in simpler words, for the whole class. */
export interface AdaptedContent {
	title: string;
	sections: NoteSection[];
	steps: string[];
	tasks: WorksheetTask[];
}

/** The review's check question: `answer` is the correct option as written (or its letter). */
export interface CheckQuestion {
	text: string;
	options: string[];
	answer: string;
	hint: string;
	feedback: string;
}

/** Index of the correct option, as `CheckQuestion::correct` in the backend. */
export function correctOption(q: CheckQuestion): number | null {
	const norm = (s: string) => s.trim().replace(/\.+$/, '').toLowerCase();
	const a = norm(q.answer);
	const at = q.options.findIndex((o) => norm(o) === a);
	if (at >= 0) return at;
	const m = /^([a-z])(\)|\.|$)/.exec(a);
	if (!m) return null;
	const i = m[1].charCodeAt(0) - 97;
	return i < q.options.length ? i : null;
}
