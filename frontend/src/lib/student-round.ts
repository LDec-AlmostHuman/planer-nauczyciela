// Phase 11 helpers for the student round: limits, the wizard/editor draft, labels.
// COMPLIANCE-REVIEW: CR-04 - the round collects anonymous answers; no names are ever asked for.
import { t, type TKey } from './i18n/translations';
import { to } from './paths';
import type { PreferenceCode, Round, RoundInput } from './student-round-types';

export const MAX_OPTIONS = 8;
export const QUESTION_MAX = 300;
export const OPTION_MAX = 120;
export const ANSWER_MAX = 300;
export const DAYS_MIN = 1;
export const DAYS_MAX = 14;
/** Poll interval of the live summary while the round collects answers. */
export const ROUND_POLL_MS = 5000;

export const PREFERENCES: PreferenceCode[] = [
	'examples',
	'discussion',
	'group_work',
	'visuals',
	'practice_tasks',
	'short_explanations',
	'own_pace',
	'real_life'
];

/** Round settings as edited in the wizard (step 2) and in "Zmień pytanie". */
export interface RoundDraft {
	question: string;
	options: string[];
	ask_preferences: boolean;
	closes_in_days: number;
}

export function newRoundDraft(): RoundDraft {
	return { question: '', options: [''], ask_preferences: true, closes_in_days: 7 };
}

/** Default question for a topic (the backend uses the same text when none is sent). */
export function defaultQuestion(topic: string): string {
	return t('round.defaultQuestion', { topic: topic.trim() });
}

/** Editor draft of an existing round; the closing time becomes "days from now" (at least 1). */
export function roundToDraft(r: Round): RoundDraft {
	const left = Math.ceil((new Date(r.closes_at).getTime() - Date.now()) / 86_400_000);
	const days = Number.isFinite(left) ? Math.min(DAYS_MAX, Math.max(DAYS_MIN, left)) : 7;
	return { question: r.question, options: r.options.length ? [...r.options] : [''], ask_preferences: r.ask_preferences, closes_in_days: days };
}

/** Request body: trimmed texts, empty options dropped, days kept within 1-14. */
export function roundBody(d: RoundDraft): RoundInput {
	const days = Math.floor(Number(d.closes_in_days) || 7);
	return {
		question: d.question.trim(),
		options: d.options.map((o) => o.trim()).filter(Boolean).slice(0, MAX_OPTIONS),
		ask_preferences: d.ask_preferences,
		closes_in_days: Math.min(DAYS_MAX, Math.max(DAYS_MIN, days))
	};
}

/** True when the round can be sent: a question and a valid number of days. */
export function roundReady(d: RoundDraft): boolean {
	const days = Number(d.closes_in_days);
	return !!d.question.trim() && Number.isInteger(days) && days >= DAYS_MIN && days <= DAYS_MAX;
}

/** Translated "what helps you learn" label; unknown codes as given. */
export function prefLabel(code: string): string {
	const key = `round.pref_${code}` as TKey;
	const text = t(key);
	return text === key ? code : text;
}

/** Full public link of a round: `here` (origin + base path) + `/u/{token}`. Phase 27 (the pilot teacher's
 * test 3): on the kit in a classroom the laptop's address in the class's network, as for the
 * class code (`classLink`) - the teacher's own 127.0.0.1 opened on no phone. */
export function roundUrl(path: string, pupilBase = ''): string {
	return pupilBase ? `${pupilBase.replace(/\/+$/, '')}${path}` : `${location.origin}${to(path)}`;
}
