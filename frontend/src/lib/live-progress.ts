// Live progress of a generation (2026-11-10, user: show that it works and the estimated time,
// not a spinner): the gateway's snapshot of the running task, via GET /api/progress/{id}.

/** Snapshot of the running task (counts only). */
export interface LiveSnapshot {
	/** `reading` (the model reads the task) or `writing`. */
	phase: 'reading' | 'writing';
	/** The step besides writing lessons: `requirements_unit` = which podstawa requirements the unit
	 * develops, `requirements` = matching them to the lessons (2026-11-10). */
	label: 'requirements_unit' | 'requirements' | null;
	elapsed_secs: number;
	/** Seconds in the current phase (reading this request, or writing it). */
	phase_secs: number;
	tokens: number;
	tokens_per_sec: number | null;
	/** Lessons of the task (0 = not counted in lessons). */
	items_total: number;
	/** The lesson being written now (1-based; 0 while reading). */
	item_current: number;
	/** Seconds per lesson including reading - for the lessons still queued. */
	secs_per_item: number | null;
	eta_secs: number | null;
	/** The labelled step's count, e.g. matching the requirements of lesson 3 of 9 (0 = not counted). */
	step_current?: number;
	step_total?: number;
}

/** Hours, minutes and seconds of a duration. */
export function split(secs: number): { h: number; m: number; s: number } {
	const total = Math.max(0, Math.round(secs));
	return { h: Math.floor(total / 3600), m: Math.floor((total % 3600) / 60), s: total % 60 };
}

/** Time left for this task and the queued lessons after it (null when not known yet). */
export function etaWithQueue(snap: LiveSnapshot | null, queuedLessons: number): number | null {
	if (!snap || snap.eta_secs === null) return null;
	if (queuedLessons <= 0) return snap.eta_secs;
	if (snap.secs_per_item === null) return null;
	return snap.eta_secs + queuedLessons * snap.secs_per_item;
}

/** Share done for the bar: the labelled step's count while one runs, else lessons when counted,
 * else time spent against the estimate. 2026-11-11 (manual screenshots of the full-year run): the
 * requirements map counts its steps ("krok 28 z 53"), but the bar still followed the lessons -
 * empty or full depending on the moment. */
export function share(snap: LiveSnapshot | null): number {
	if (!snap) return 0;
	const steps = snap.step_total ?? 0;
	if (snap.label !== null && steps > 0) return Math.max(0, (snap.step_current ?? 0) - 0.5) / steps;
	if (snap.items_total > 0) return Math.max(0, snap.item_current - 0.5) / snap.items_total;
	if (snap.eta_secs === null) return 0;
	return snap.elapsed_secs / Math.max(1, snap.elapsed_secs + snap.eta_secs);
}
