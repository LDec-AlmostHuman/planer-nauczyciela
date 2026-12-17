// Phase 27 (the pilot teacher's tests 3 and 4, 2026-12-14): what the teacher's own words ask for. The same
// word rules as `domain::studio::asks` in the backend, here for the wizard: the pilot teacher ticked "zadania"
// and wrote "w programie exel", and the pack had no file the pupils could work in. No imports, so
// the rules are tested on their own (`tests/studio-asks.test.mjs`).

/** Lower case without Polish diacritics, so "Ćwiczeń" and "cwiczen" read the same. */
export function plain(text: string): string {
	return text.toLowerCase().replace(/ł/g, 'l').normalize('NFD').replace(/[̀-ͯ]/g, '');
}

/** Words just before a material that turn the request round ("bez kartkówki"). */
const NOT = ['bez', 'usun', 'nie', 'zamiast', 'skresl', 'wyrzuc', 'pomin'];

/** True when `stem` starts a word of `text` (already plain) and the two words before it do not
 * refuse it. */
function named(text: string, stem: string): boolean {
	for (let i = text.indexOf(stem); i >= 0; i = text.indexOf(stem, i + 1)) {
		const before = text.slice(0, i);
		if (/[\p{L}\p{N}]$/u.test(before)) continue;
		const words = before.split(/[^\p{L}\p{N}]+/u).filter(Boolean).slice(-2);
		if (!words.some((w) => NOT.some((n) => w === n || (n.length > 3 && w.startsWith(n))))) return true;
	}
	return false;
}

/** The lesson works in a spreadsheet ("w programie exel", "arkusz kalkulacyjny"). */
export function wantsSpreadsheet(text: string): boolean {
	const t = plain(text);
	return ['excel', 'exel', 'xlsx', 'arkusz kalkulac', 'arkusza kalkulac', 'arkuszu kalkulac'].some((s) => named(t, s));
}

/** Materials in which pupils get tasks. */
const WITH_TASKS = ['worksheet', 'spreadsheet', 'quiz', 'test'];

/**
 * Materials the request needs and the pack lacks: a spreadsheet when the teacher's words name
 * one; a worksheet when exercise types are ticked and nothing in the pack has tasks for pupils.
 */
export function packLacks(pack: string[], exercises: string[], words: string): ('worksheet' | 'spreadsheet')[] {
	if (!pack.includes('spreadsheet') && wantsSpreadsheet(words)) return ['spreadsheet'];
	if (exercises.length && !pack.some((k) => WITH_TASKS.includes(k))) return ['worksheet'];
	return [];
}
