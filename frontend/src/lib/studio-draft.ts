// Phase 27 (the pilot teacher's test 3: "cofnięcie kasuje wszystkie wpisane dane"): what the teacher typed in
// "Nowa lekcja" is kept in this browser tab, so Back, a reload or a look at another page does not
// lose it. Only this tab (sessionStorage), only this user, cleared on logout. No imports, so the
// rules are tested on their own (`tests/studio-draft.test.mjs`).

const PREFIX = 'planer.nowa-lekcja.';

/** The kept wizard. */
export interface Kept<D> {
	draft: D;
	/** The default question for the pupils last filled in. */
	lastDefault: string;
	/** The lesson already made from this draft (empty: none yet). */
	created: string;
}

/** A kept draft laid over a fresh one: only known fields, only values of the same shape - a draft
 * kept by an older build cannot bring a field the wizard does not know. */
export function merge<D extends object>(fresh: D, kept: unknown): D {
	if (!kept || typeof kept !== 'object') return fresh;
	const out = { ...fresh } as Record<string, unknown>;
	for (const [k, now] of Object.entries(fresh)) {
		const was = (kept as Record<string, unknown>)[k];
		if (was === undefined) continue;
		const loose = now === null || was === null;
		if (loose || (typeof was === typeof now && Array.isArray(was) === Array.isArray(now))) out[k] = was;
	}
	return out as D;
}

/** Read the kept draft of this user; `null` when there is none or it cannot be read. */
export function readDraft<D extends object>(store: Storage, user: string, fresh: D): Kept<D> | null {
	try {
		const raw = JSON.parse(store.getItem(PREFIX + user) ?? 'null') as Partial<Kept<D>> | null;
		if (!raw || typeof raw.draft !== 'object') return null;
		return {
			draft: merge(fresh, raw.draft),
			lastDefault: typeof raw.lastDefault === 'string' ? raw.lastDefault : '',
			created: typeof raw.created === 'string' ? raw.created : ''
		};
	} catch {
		return null;
	}
}

/** Keep the draft; a full or blocked storage only means it is not kept. */
export function keepDraft<D extends object>(store: Storage, user: string, kept: Kept<D>): void {
	try {
		store.setItem(PREFIX + user, JSON.stringify(kept));
	} catch {
		// not kept
	}
}

/** Forget the draft of one user, or (logout) of everyone in this tab. */
export function dropDraft(store: Storage, user?: string): void {
	try {
		for (const k of Object.keys(store)) if (user ? k === PREFIX + user : k.startsWith(PREFIX)) store.removeItem(k);
	} catch {
		// nothing kept
	}
}

/**
 * Should the wizard open with the kept draft? An unfinished one always, unless the teacher came
 * from another class's card; one already turned into a lesson only when they went back to it
 * (the browser's Back, a reload, or the lesson page's "Wróć do danych lekcji").
 */
export function shouldRestore(kept: { created: string; draft: { class_id: string } }, goingBack: boolean, wantedClass: string | null): boolean {
	if (goingBack) return true;
	if (kept.created) return false;
	return !wantedClass || !kept.draft.class_id || kept.draft.class_id === wantedClass;
}
