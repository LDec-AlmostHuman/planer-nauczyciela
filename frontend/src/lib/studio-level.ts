// Phase 21 (2026-12-10, the pilot teacher: "Prostota - tylko niezbędne funkcje"; the user: "guide from very
// simple to very advanced"): what each interface level shows in "Nowa lekcja". Simple keeps
// the pilot teacher's list - class, topic, length, difficulty, teaching method, the teacher's requirements and
// the materials. Standard adds the start mode, sources, the class's stage and the knowledge check;
// advanced adds the exercise types. Phase 24 A: the lesson forms joined the method list.
import type { WizardDraft } from './studio';
import type { UiLevel } from './types';

export const UI_LEVELS: UiLevel[] = ['simple', 'standard', 'advanced'];

/** True when `level` shows at least as much as `min`. */
export function atLeast(level: UiLevel, min: UiLevel): boolean {
	return UI_LEVELS.indexOf(level) >= UI_LEVELS.indexOf(min);
}

/** The teaching method as the backend expects it: a code from the list, the teacher's own
 * words, or nothing when the assistant chooses. */
export function methodSetting(method: string, own: string): string | undefined {
	// Phase 24 A: "powtórzenie wiadomości" is the stage "revise", not a method.
	if (method === 'auto' || method === 'revision') return undefined;
	if (method === 'own') return own.trim() || undefined;
	return method;
}

/** Copy of the draft in which every field the level hides is back at its default, so a choice
 * made earlier in a fuller view cannot steer the lesson unseen. A simple-level revision lesson
 * tells the assistant the class is revising, which the hidden "stage" field would have said. */
export function visibleDraft(d: WizardDraft, level: UiLevel): WizardDraft {
	const std = atLeast(level, 'standard');
	const adv = atLeast(level, 'advanced');
	return {
		...d,
		start_mode: std ? d.start_mode : 'options',
		knowledge_level: std ? d.knowledge_level : d.method === 'revision' ? 'revise' : 'new',
		sources_mode: std ? d.sources_mode : 'suggest',
		source_ids: std ? d.source_ids : [],
		check_type: std ? d.check_type : 'auto',
		culture: std && d.culture,
		exercise_types: adv ? d.exercise_types : []
	};
}
