// Phase 23 Stage 3, step A2 (2026-12-12): the time a signed-in pupil spends on a part of a lesson.
// Only time with the page on screen and the pupil there counts: a hidden tab or a phone left on
// the desk stops the clock. No imports, so the rule is tested on its own
// (`tests/pupil-activity.test.mjs`).

/** Without a touch, a key or a scroll for this long the pupil is taken as away (reading one
 * screen takes less). */
export const IDLE_MS = 3 * 60 * 1000;

/** How often the page reports. */
export const REPORT_MS = 30 * 1000;

/** The clock of one part on screen; `now` in milliseconds comes from the caller. */
export class PartClock {
	private counted = 0;
	private last: number;
	private touched: number;
	private shown: boolean;

	constructor(now: number, shown = true) {
		this.shown = shown;
		this.last = now;
		this.touched = now;
	}

	private advance(now: number): void {
		if (this.shown) this.counted += Math.max(0, Math.min(now, this.touched + IDLE_MS) - this.last);
		this.last = Math.max(this.last, now);
	}

	/** The pupil touched, typed or scrolled. */
	touch(now: number): void {
		this.advance(now);
		this.touched = now;
	}

	/** The page went to the background, or came back. */
	show(now: number, shown: boolean): void {
		this.advance(now);
		this.shown = shown;
		if (shown) this.touched = now;
	}

	/** Whole seconds since the last `take`; the rest of a second waits for the next one. */
	take(now: number): number {
		this.advance(now);
		const s = Math.floor(this.counted / 1000);
		this.counted -= s * 1000;
		return s;
	}
}
