// Phase 23 Stage 3: adapting lessons to each pupil, as the API gives it (`routes/adapt`). A pupil
// is a register number; what is kept is what to do for them, not why.
import type { LearnPrefs } from './pupil-class';

/** The zalecenia the teacher can tick, in order (the server's `domain::adapt::profile::NEEDS`). */
export const NEEDS = [
	'more_time',
	'shorter_texts',
	'step_by_step',
	'plain_language',
	'large_print',
	'visual_support',
	'fewer_tasks',
	'extended'
] as const;

/** The longest note (characters). */
export const NOTE_MAX = 300;

/** One number's profile as the teacher sees it. */
export interface PupilProfile {
	number: number;
	/** Ticked zalecenia (`NEEDS`). */
	needs: string[];
	note: string;
	/** The pupil's own "Jak chcesz się uczyć?", once chosen. */
	choices: LearnPrefs | null;
}
