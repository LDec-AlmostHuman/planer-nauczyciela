// Phase 12 - class roster helpers (CR-01): option lists, labels, the anonymous profile note.
// COMPLIANCE-REVIEW: CR-01 - names never leave the roster; only counts reach the class profile
// (and through it the assistant), and only after the teacher confirms.
import { t, type TKey } from './i18n/translations';
import type { NeedCode, RosterCounts, Student, StudentInput, SupportLevel } from './roster-types';

export const NEED_CODES: NeedCode[] = ['dyslexia', 'adhd', 'hearing', 'vision', 'gifted', 'polish_l2', 'health', 'other'];
export const SUPPORT_LEVELS: SupportLevel[] = ['none', 'light', 'strong'];
export const NAME_MAX = 60;
export const NOTE_MAX = 300;
/** The class profile's needs note is at most this long. */
const PROFILE_NOTE_MAX = 500;

/** Translation of a need code, e.g. "dysleksja"; unknown codes as given. */
export function needLabel(code: string): string {
	const key = `roster.need_${code}` as TKey;
	const text = t(key);
	return text === key ? code : text;
}

/** Translation of a support level. */
export function supportLabel(level: string): string {
	const key = `roster.support_${level}` as TKey;
	const text = t(key);
	return text === key ? level : text;
}

/** "1 osoba", "3 osoby", "5 osób" (Polish plural; English one/many). */
export function people(n: number): string {
	if (n === 1) return t('roster.personOne', { n });
	const last = n % 10;
	const tens = n % 100;
	return last >= 2 && last <= 4 && !(tens >= 12 && tens <= 14) ? t('roster.personFew', { n }) : t('roster.personMany', { n });
}

/**
 * Anonymous needs note for the class profile, e.g. "3 osoby: dysleksja; 1 osoba: ADHD; 2 osoby:
 * silne wsparcie; 1 osoba: IPET" - most frequent first, at most 500 characters (whole parts only).
 */
export function needsNote(c: RosterCounts): string {
	const parts = [
		...c.needs.filter((n) => n.count > 0).map((n) => ({ count: n.count, text: needLabel(n.code) })),
		...c.support.filter((s) => s.count > 0 && s.level !== 'none').map((s) => ({ count: s.count, text: supportLabel(s.level) })),
		...(c.ipet > 0 ? [{ count: c.ipet, text: t('roster.ipetBadge') }] : [])
	].sort((a, b) => b.count - a.count);
	let note = '';
	for (const p of parts) {
		const next = `${note ? `${note}; ` : ''}${people(p.count)}: ${p.text}`;
		if (next.length > PROFILE_NOTE_MAX) break;
		note = next;
	}
	return note;
}

/** Empty form of a new student. */
export function emptyStudent(): StudentInput {
	return { name: '', needs: [], support: 'none', ipet: false, note: null };
}

/** Request body: trimmed name and note (an empty note is null). */
export function studentBody(s: StudentInput): StudentInput {
	return { name: s.name.trim(), needs: s.needs, support: s.support, ipet: s.ipet, note: s.note?.trim() || null };
}

/** Students sorted by name, Polish collation. */
export function byName(list: Student[]): Student[] {
	return [...list].sort((a, b) => a.name.localeCompare(b.name, 'pl'));
}
