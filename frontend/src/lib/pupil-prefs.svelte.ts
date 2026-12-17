// Phase 23 Stage 1 (the pilot teacher's "Jak chcesz się uczyć?"): the pupil's choice. Without signing in it is
// kept only in this browser (`localStorage`) and never sent anywhere. A blocked or empty storage
// (a private window) just means nothing chosen, and a choice then lasts for this visit only.
// Phase 23 Stage 3 (A1, 2026-12-12): a signed-in pupil's choice is kept with their register number
// instead (`pupil-session.svelte.ts`) and not in this browser - a school computer has many users.
import { PREF_KEYS, parsePrefs, PREFS_STORAGE, type LearnPrefs } from './pupil-class';

function load(): LearnPrefs {
	try {
		return parsePrefs(localStorage.getItem(PREFS_STORAGE));
	} catch {
		return parsePrefs(null);
	}
}

/** The pupil's choice (shared by the class page and the lesson page). */
export const learn = $state<LearnPrefs>(load());

/** Where the choice goes: "device", or the signed-in pupil's number - and whether the last save
 * there failed (the choice then lasts for this visit). */
export const kept = $state<{ where: 'device' | 'number'; failed: boolean }>({ where: 'device', failed: false });

let saveToNumber: ((choice: LearnPrefs) => Promise<void>) | null = null;

function apply(choice: LearnPrefs): void {
	for (const k of PREF_KEYS) learn[k] = choice[k];
}

/** A pupil signed in: their own choice, when there is one, and later changes go to their number. */
export function useNumber(choice: LearnPrefs | null, save: (choice: LearnPrefs) => Promise<void>): void {
	saveToNumber = save;
	kept.where = 'number';
	kept.failed = false;
	if (choice) apply(choice);
}

/** Signed out: back to what this device keeps. */
export function useDevice(): void {
	if (!saveToNumber) return;
	saveToNumber = null;
	kept.where = 'device';
	kept.failed = false;
	apply(load());
}

/** Keep the choice: with the signed-in pupil's number, else on this device. */
export function saveLearn(): void {
	if (saveToNumber) {
		saveToNumber($state.snapshot(learn)).then(
			() => (kept.failed = false),
			() => (kept.failed = true)
		);
		return;
	}
	try {
		localStorage.setItem(PREFS_STORAGE, JSON.stringify(learn));
	} catch {
		// Storage blocked: the choice lasts for this visit only.
	}
}
