// Phase 23 Stage 3, step A4: a pupil's report as the API gives it (`routes/adapt/report.rs`), and
// how the page reads it: minutes, weeks, the share of points. A pupil is a register number.
import type { LearnPrefs } from './pupil-class';

export interface ReportPart {
	/** Kind of material, or "check". */
	part: string;
	seconds: number;
	opens: number;
}

export interface ReportLesson {
	design_id: string;
	topic: string;
	/** In the year plan. */
	date: string | null;
	shared: boolean;
	first_day: string;
	/** The last day the pupil was there. */
	day: string;
	days: number;
	parts: ReportPart[];
	check: { tries: number; first_right: boolean | null; right: boolean; ticked: number; items: number } | null;
	/** The pupil has an approved version of their own. */
	own: boolean;
}

export interface ReportWork {
	id: string;
	title: string;
	source: string;
	given_at: string;
	submitted_at: string | null;
	state: 'todo' | 'missed' | 'started' | 'submitted' | 'returned';
	points: number | null;
	/** The points are the result: otherwise the open tasks still wait for the teacher. */
	graded: boolean;
	max: number;
	mark: string | null;
	feedback: string | null;
}

export interface Suggestion {
	need: string;
	change: 'add' | 'remove';
	reason: string;
	state: 'open' | 'accepted' | 'dismissed';
}

export interface PupilReport {
	number: number;
	needs: string[];
	note: string;
	choices: LearnPrefs | null;
	lessons: ReportLesson[];
	time: { day: string; seconds: number }[];
	works: ReportWork[];
	summary: { summary: string; suggestions: Suggestion[]; made_at: string } | null;
	/** Enough recorded for a summary. */
	enough: boolean;
	/** The teacher's assistant is their own chat. */
	chat: boolean;
}

/** One column of a small chart. */
export interface Column {
	label: string;
	/** 0 - 1 of the chart's height. */
	share: number;
	/** The value as text. */
	text: string;
	/** Everything, for the tooltip and a screen reader. */
	title: string;
}

/** Whole minutes, rounded. */
export function minutes(seconds: number): number {
	return Math.round(seconds / 60);
}

/** All of a lesson's time. */
export function lessonSeconds(l: Pick<ReportLesson, 'parts'>): number {
	return l.parts.reduce((n, p) => n + p.seconds, 0);
}

/** The Monday of a day's week (both `YYYY-MM-DD`; no time zones involved). */
export function weekOf(day: string): string {
	const d = new Date(`${day}T00:00:00Z`);
	d.setUTCDate(d.getUTCDate() - ((d.getUTCDay() + 6) % 7));
	return d.toISOString().slice(0, 10);
}

/**
 * Time by week, from the first recorded week to the last, empty weeks between them included (a
 * break is something to see); at most the last `max` weeks.
 */
export function weeks(time: { day: string; seconds: number }[], max = 10): { week: string; seconds: number }[] {
	if (!time.length) return [];
	const sums = new Map<string, number>();
	for (const t of time) sums.set(weekOf(t.day), (sums.get(weekOf(t.day)) ?? 0) + t.seconds);
	const keys = [...sums.keys()].sort();
	const out: { week: string; seconds: number }[] = [];
	const d = new Date(`${keys[0]}T00:00:00Z`);
	for (const last = keys[keys.length - 1]; d.toISOString().slice(0, 10) <= last; d.setUTCDate(d.getUTCDate() + 7)) {
		const week = d.toISOString().slice(0, 10);
		out.push({ week, seconds: sums.get(week) ?? 0 });
	}
	return out.slice(-max);
}

/** The graded works, as a share of the maximum (a test waiting for its grade is not a result yet). */
export function scored(works: ReportWork[]): (ReportWork & { points: number; percent: number })[] {
	return works.flatMap((w) => (w.graded && w.points !== null && w.max > 0 ? [{ ...w, points: w.points, percent: Math.round((w.points / w.max) * 100) }] : []));
}
