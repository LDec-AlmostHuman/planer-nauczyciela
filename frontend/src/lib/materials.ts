// Unit materials helpers: plan wynikowy levels and the editing draft of one unit.
import { lines } from './programme';
import type { RequirementLevel, Requirements, SupportExercise, UnitMaterials } from './types';

/** Plan wynikowy levels, from the lowest grade (dopuszczający) to the highest (celujący). */
export const REQ_LEVELS: RequirementLevel[] = ['konieczne', 'podstawowe', 'rozszerzajace', 'dopelniajace', 'wykraczajace'];

/** Difficulty levels of the graded support exercises. */
export const SUPPORT_LEVELS: SupportExercise['level'][] = [1, 2, 3];

/** One editable two-field row: term + definition, or question + answer. */
export interface Pair {
	a: string;
	b: string;
}

/** Editable form of one unit's materials (requirement lists as text, one item per line). */
export interface MaterialsDraft {
	summary: string;
	terms: Pair[];
	exercises: Pair[];
	requirements: Record<RequirementLevel, string>;
	explanation: string;
	worked_example: string;
	diagnostic: Pair[];
	graded: SupportExercise[];
	catch_up: string;
}

export function toMaterialsDraft(c: UnitMaterials): MaterialsDraft {
	const requirements = {} as Record<RequirementLevel, string>;
	for (const lv of REQ_LEVELS) requirements[lv] = (c.requirements[lv] ?? []).join('\n');
	return {
		summary: c.summary,
		terms: c.key_terms.map((k) => ({ a: k.term, b: k.definition })),
		exercises: c.exercises.map((q) => ({ a: q.question, b: q.answer })),
		requirements,
		explanation: c.support.explanation,
		worked_example: c.support.worked_example,
		diagnostic: c.support.diagnostic.map((q) => ({ a: q.question, b: q.answer })),
		graded: c.support.exercises.map((x) => ({ ...x })),
		catch_up: c.support.catch_up
	};
}

/** Trimmed rows without the completely empty ones. */
function pairs(rows: Pair[]): Pair[] {
	return rows.map((r) => ({ a: r.a.trim(), b: r.b.trim() })).filter((r) => r.a || r.b);
}

/** Materials as the backend expects them; empty rows are dropped. */
export function fromMaterialsDraft(d: MaterialsDraft): UnitMaterials {
	const requirements = {} as Requirements;
	for (const lv of REQ_LEVELS) requirements[lv] = lines(d.requirements[lv]);
	return {
		summary: d.summary.trim(),
		key_terms: pairs(d.terms).map((p) => ({ term: p.a, definition: p.b })),
		exercises: pairs(d.exercises).map((p) => ({ question: p.a, answer: p.b })),
		requirements,
		support: {
			explanation: d.explanation.trim(),
			worked_example: d.worked_example.trim(),
			diagnostic: pairs(d.diagnostic).map((p) => ({ question: p.a, answer: p.b })),
			exercises: d.graded
				.map((x) => ({ question: x.question.trim(), hint: x.hint.trim(), answer: x.answer.trim(), level: x.level }))
				.filter((x) => x.question || x.hint || x.answer),
			catch_up: d.catch_up.trim()
		}
	};
}
