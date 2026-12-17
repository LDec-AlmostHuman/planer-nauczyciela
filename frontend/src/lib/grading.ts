// Phase 12 - grading (CR-02) helpers: option lists, labels, the scale lookup and its checks.
// COMPLIANCE-REVIEW: CR-02 - no AI anywhere in grading. Missing data is a state, never 0: nothing
// here turns an empty value into a number. The backend computes the real results; the lookup below
// only drives the admin preview.
import { t, type TKey } from './i18n/translations';
import type { Area, AssessmentKind, Category, EntryState, Rounding, Threshold } from './grading-types';

export const CATEGORIES: Category[] = ['sprawdzian', 'kartkowka', 'odpowiedz', 'praca_domowa', 'projekt', 'aktywnosc', 'inne'];
export const AREAS: Area[] = ['knowledge', 'participation'];
export const KINDS: AssessmentKind[] = ['points', 'criterion', 'grade'];
export const STATES: EntryState[] = ['value', 'not_graded', 'absent', 'not_applicable'];
export const ROUNDINGS: Rounding[] = ['none', 'one_decimal', 'integer'];
export const LEVELS_MIN = 2;
export const LEVELS_MAX = 10;
export const COMMENT_MAX = 200;

/** Translation of an option code, e.g. gLabel('cat', 'kartkowka') -> grading.cat_kartkowka. */
export function gLabel(group: 'cat' | 'area' | 'kind' | 'state' | 'round', code: string): string {
	const key = `grading.${group}_${code}`;
	const text = t(key as TKey);
	return text === key ? code : text;
}

/** Number with the locale's decimal separator; `digits` fixed places, or up to 2 when omitted. */
export function fmtNum(n: number, digits?: number): string {
	const s = digits === undefined ? String(Number(n.toFixed(2))) : n.toFixed(digits);
	return s.replace('.', t('grading.decimalSep'));
}

/** Parse a number typed with a comma or a dot; empty or invalid text is null (never 0). */
export function parseNum(text: string): number | null {
	const s = text.trim().replace(',', '.');
	if (!s) return null;
	const n = Number(s);
	return Number.isFinite(n) ? n : null;
}

/** The scale's rounding, applied to a percentage before the lookup. */
export function applyRounding(percent: number, rounding: Rounding): number {
	if (rounding === 'integer') return Math.round(percent);
	if (rounding === 'one_decimal') return Math.round(percent * 10) / 10;
	return percent;
}

/** Threshold the percentage falls into: the last one whose `from` is not above it. */
export function lookup(thresholds: Threshold[], percent: number, rounding: Rounding): Threshold | null {
	const p = applyRounding(percent, rounding);
	if (p < 0 || p > 100) return null;
	let hit: Threshold | null = null;
	for (const th of thresholds) if (th.from <= p) hit = th;
	return hit;
}

/**
 * Problems of a threshold list as translation keys (empty when the scale is valid): at least two
 * rows, the first from 0, each within 0-100 and strictly above the previous one, labels and
 * numeric values present. Intervals run "from X up to below the next from", the last up to 100.
 */
export function scaleProblems(name: string, thresholds: Threshold[]): TKey[] {
	const out = new Set<TKey>();
	if (!name.trim()) out.add('grading.chkName');
	if (thresholds.length < 2) out.add('grading.chkTooFew');
	const froms = thresholds.map((th) => th.from);
	if (froms.some((f) => f == null || !Number.isFinite(f) || f < 0 || f > 100)) out.add('grading.chkRange');
	if (thresholds.length && froms[0] !== 0) out.add('grading.chkFirstZero');
	for (let i = 1; i < froms.length; i++) if (!(froms[i] > froms[i - 1])) out.add('grading.chkIncreasing');
	if (thresholds.some((th) => !th.label?.trim())) out.add('grading.chkLabel');
	if (thresholds.some((th) => th.value == null || !Number.isFinite(th.value))) out.add('grading.chkValue');
	return [...out];
}

/** Today as YYYY-MM-DD in local time (default date of a new assessment). */
export function today(): string {
	const d = new Date();
	const p = (n: number) => String(n).padStart(2, '0');
	return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}`;
}
