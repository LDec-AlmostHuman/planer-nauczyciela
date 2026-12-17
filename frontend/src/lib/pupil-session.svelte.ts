// Phase 23 Stage 2 (H2) and Stage 3 (A1): the pupil signed in on a class's pages with register
// number and PIN - a number, never a person. One state for "Prace domowe" and the lesson pages;
// when the portal adapts lessons (`adapts`), signing in also brings the pupil's own "Jak chcesz
// się uczyć?" and keeps later changes with the number.
import { api } from './api';
import { STATIC_DEMO } from './demo';
import type { PupilMe } from './pupil-class-types';
import { useDevice, useNumber } from './pupil-prefs.svelte';

/** `me`: the signed-in pupil, `null` - nobody; `loaded`: the server has said which. */
export const pupil = $state<{ me: PupilMe | null; loaded: boolean }>({ me: null, loaded: false });

const url = (code: string) => `/api/public/class/${code}/pupil`;

function set(code: string, me: PupilMe | null): void {
	pupil.me = me;
	pupil.loaded = true;
	if (me?.adapts) useNumber(me.learn ?? null, (choice) => api('PUT', `${url(code)}/learn`, choice));
	else useDevice();
}

/** Who is signed in to this class (nobody: the server answers 401). */
export async function loadPupil(code: string): Promise<void> {
	let me: PupilMe | null = null;
	try {
		me = await api<PupilMe>('GET', url(code));
	} catch {
		me = null;
	}
	set(code, me);
}

/** Sign in with the number and the PIN from the slip; throws the API's error. */
export async function signInPupil(code: string, number: number, pin: string): Promise<void> {
	set(code, await api<PupilMe>('POST', url(code), { number, pin }));
}

/** Sign out; a failed call only leaves the session to its end (one school day). */
export async function signOutPupil(code: string): Promise<void> {
	try {
		await api('DELETE', url(code));
	} catch {
		// The session ends anyway at the end of the day.
	}
	set(code, null);
}

/** What a lesson page reports for a signed-in pupil (step A2; the server's `Report`). */
export interface ActivityReport {
	/** The part on screen: a kind of material, or `CHECK_TAB`. */
	part?: string;
	opened?: boolean;
	seconds?: number;
	/** "Sprawdź, co potrafisz": the answer was right or not. */
	answered?: boolean;
	/** "Czy potrafię...?": ticked and all. */
	ticked?: [number, number];
}

/** Send it and forget it: `keepalive` lets the last one out as the page closes; a lost report only
 * makes the record a little shorter. Nothing without a signed-in pupil. */
export function reportActivity(code: string, lesson: string, report: ActivityReport): void {
	if (STATIC_DEMO || !pupil.me?.adapts) return;
	fetch(`/api/public/class/${code}/lessons/${lesson}/activity`, {
		method: 'POST',
		credentials: 'same-origin',
		keepalive: true,
		headers: { 'content-type': 'application/json' },
		body: JSON.stringify(report)
	}).catch(() => {});
}
