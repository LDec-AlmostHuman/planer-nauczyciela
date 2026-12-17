// Phase 23 Stage 1 (the pilot teacher's prototype, the pupils' side): the rules of the pupils' pages of a
// class - the class code as typed and shown, the link pupils open, "Jak chcesz się uczyć?" kept
// only in the pupil's browser, and the lesson's tabs. The server has the same code rules
// (`domain::studio::pupil`). No imports, so the rules are tested on their own
// (`tests/pupil-class.test.mjs`).

/** The class code's characters: capitals and digits without 0, O, 1 and I. */
export const CODE_ALPHABET = 'ABCDEFGHJKLMNPQRSTUVWXYZ23456789';
/** Characters of a class code. */
export const CODE_LEN = 8;

/** A typed code as shown ("ABCD-EFGH"): any case, spaces and dashes dropped; `null` when it
 * cannot be a code. */
export function normalizeCode(input: string): string | null {
	const c = input.replace(/[\s-]/g, '').toUpperCase();
	if (c.length !== CODE_LEN || [...c].some((ch) => !CODE_ALPHABET.includes(ch))) return null;
	return `${c.slice(0, CODE_LEN / 2)}-${c.slice(CODE_LEN / 2)}`;
}

/**
 * The link pupils open: on the kit in a classroom the laptop's address in the school's network
 * (`pupilBase`, the portal's `PUPIL_BASE_URL`), else the address the teacher uses (`here`: the
 * page's origin and base path).
 */
export function classLink(pupilBase: string, here: string, code: string): string {
	return `${(pupilBase || here).replace(/\/+$/, '')}/klasa/${code}`;
}

/**
 * Phase 27 (the pilot teacher's test 3): the pupils' links open on this computer alone - a kit started the
 * usual way listens only on 127.0.0.1, and no address in the class's network is set.
 */
export function opensOnlyHere(pupilBase: string, hostname: string): boolean {
	return !pupilBase && /^(localhost|127(\.\d+){3}|\[?::1\]?)$/i.test(hostname);
}

/** "Jak chcesz się uczyć?" - the prototype's four adaptations, chosen by the pupil. */
export interface LearnPrefs {
	/** Prosty język: the adapted version first. */
	plain: boolean;
	/** Instrukcje krok po kroku: the steps of every task. */
	steps: boolean;
	/** Większy tekst. */
	large: boolean;
	/** Tryb skupienia: one part at a time, nothing around it. */
	focus: boolean;
}

export const PREF_KEYS = ['plain', 'steps', 'large', 'focus'] as const;

/** Where the choice is kept: this browser only, never sent anywhere. */
export const PREFS_STORAGE = 'planer.pupil.learn';

/** The kept choice; anything unreadable is "nothing chosen". */
export function parsePrefs(raw: string | null): LearnPrefs {
	let v: Record<string, unknown> = {};
	try {
		const parsed: unknown = JSON.parse(raw ?? '{}');
		if (parsed && typeof parsed === 'object') v = parsed as Record<string, unknown>;
	} catch {
		v = {};
	}
	return { plain: v.plain === true, steps: v.steps === true, large: v.large === true, focus: v.focus === true };
}

/** The tab of "Sprawdź, co potrafisz" (the review's checklist and check question). */
export const CHECK_TAB = 'check';

/**
 * The lesson's tabs: the pupils' kinds in the prototype's order (`ordered`, from `pupilKinds`);
 * the adapted version ("W prostym języku") last - or first when the pupil chose "Prosty język";
 * then "Sprawdź, co potrafisz" when the review has something to check.
 */
export function lessonTabs(ordered: string[], hasAdapted: boolean, plain: boolean, canCheck: boolean): string[] {
	const tabs = hasAdapted ? (plain ? ['adapted', ...ordered] : [...ordered, 'adapted']) : [...ordered];
	return canCheck ? [...tabs, CHECK_TAB] : tabs;
}

/** "Ważny do": the end of the chosen day in the teacher's own time, as the server takes it. */
export function endOfDay(day: string): string | null {
	const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(day);
	if (!m) return null;
	const d = new Date(Number(m[1]), Number(m[2]) - 1, Number(m[3]), 23, 59, 59);
	return Number.isNaN(d.getTime()) ? null : d.toISOString();
}

/** The day of an expiry for the date field, in the teacher's own time ("" when none). */
export function dayOf(iso: string | null | undefined): string {
	if (!iso) return '';
	const d = new Date(iso);
	if (Number.isNaN(d.getTime())) return '';
	const p = (n: number) => String(n).padStart(2, '0');
	return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}`;
}
