// Phase 21 (the pilot teacher: "Temat lekcji: wpisuje nauczyciel lub z rozwijanego menu zaciąganego
// automatycznie z rozkładu materiału w danym semestrze ... „Nazwa działu – nr i temat lekcji”"):
// the class's planned lessons of the current semester, grouped by dział, for the studio.
import type { Lesson, Unit } from './programme-types';

export interface PlanTopic {
	/** The topic's first hour (the studio links its pack there). */
	id: string;
	/** "12. Kampania w mediach społecznościowych" - the number is the lesson's place in the plan;
	 * Phase 22 (C3): "12-13. ..." for a topic of several hours (the menu adds its hours). */
	label: string;
	topic: string;
	/** Phase 22 (C3): lesson hours of the topic (the studio's duration). */
	hours: number;
}

export interface TopicGroup {
	/** Dział (unit) title; empty when the lesson belongs to none. */
	unit: string;
	lessons: PlanTopic[];
}

/** Semester of a `YYYY-MM-DD` date, named by its school year: September-January is the first,
 * February-August the second ("2026-1", "2026-2" for the school year 2026/2027). */
export function semester(date: string): string {
	const [y, m] = date.split('-').map(Number);
	if (m >= 9) return `${y}-1`;
	return m === 1 ? `${y - 1}-1` : `${y - 1}-2`;
}

/** Lessons with a topic in plan order, grouped by dział - this semester's, or the whole plan
 * when none falls in it (a plan prepared in the summer for September). */
export function planTopics(units: Unit[], lessons: Lesson[], today: string): TopicGroup[] {
	const now = semester(today);
	// Phase 22 (C3): one entry per topic, numbered by its hours.
	const withTopic = topicsOf(lessons).filter((hours) => hours[0].topic.trim());
	// Phase 22: lessons without dates (no timetable) are all of the plan.
	const current = withTopic.filter((hours) => hours[0].date && semester(hours[0].date) === now);
	const groups: TopicGroup[] = [];
	for (const hours of current.length ? current : withTopic) {
		const l = hours[0];
		const unit = units.find((u) => u.index === l.unit_index)?.title ?? '';
		let g = groups.at(-1);
		if (!g || g.unit !== unit) groups.push((g = { unit, lessons: [] }));
		const topic = l.topic.trim();
		g.lessons.push({ id: l.id, label: `${seqRange(hours)}. ${topic}`, topic, hours: hours.length });
	}
	return groups;
}

// Phase 22 (C3, the pilot teacher's rozkład: "Temat · 2 godz."): a topic of N hours is N lessons, one per
// hour; hours 2..N continue the topic before (`cont`). Helpers for the lessons view, the studio's
// topic menu and the tests; the server keeps the same rules (`domain::plan::blocks`). They live
// here, not in a module of their own, because the Node tests cannot follow value imports between
// `.ts` files.
/** Most hours in one topic: 4 × 45 minutes is the studio's longest lesson. */
export const TOPIC_MAX = 4;

/** Lessons in plan order, grouped by topic (each group has at least one hour). */
export function topicsOf<L extends Pick<Lesson, 'seq'> & { cont?: boolean }>(lessons: L[]): L[][] {
	const out: L[][] = [];
	for (const l of [...lessons].sort((a, b) => a.seq - b.seq)) {
		const last = out.at(-1);
		if (l.cont && last) last.push(l);
		else out.push([l]);
	}
	return out;
}

/** Topics grouped by the teaching period of their first hour, in order. */
export function topicsByPeriod(topics: Lesson[][]): { period: number; topics: Lesson[][] }[] {
	const groups: { period: number; topics: Lesson[][] }[] = [];
	for (const hours of topics) {
		const period = hours[0].period_index;
		const last = groups.at(-1);
		if (last && last.period === period) last.topics.push(hours);
		else groups.push({ period, topics: [hours] });
	}
	return groups;
}

/** Can a topic join the one before it: the same dział, together at most `TOPIC_MAX` hours. */
export function joinable(
	prev: Pick<Lesson, 'unit_index'>[] | undefined,
	hours: Pick<Lesson, 'unit_index'>[]
): boolean {
	return !!prev?.length && prev[0].unit_index === hours[0]?.unit_index && prev.length + hours.length <= TOPIC_MAX;
}

/** Lesson numbers of a topic: "5" or "5-6". */
export function seqRange(hours: Pick<Lesson, 'seq'>[]): string {
	const a = hours[0]?.seq;
	const b = hours.at(-1)?.seq;
	return a === b ? `${a}` : `${a}-${b}`;
}

/** The lessons after a teacher renamed one hour: every hour of its topic takes the new topic. */
export function shareTopic(lessons: Lesson[], saved: Lesson): Lesson[] {
	const topic = topicsOf(lessons).find((hours) => hours.some((l) => l.id === saved.id)) ?? [];
	const ids = new Set(topic.map((l) => l.id));
	return lessons.map((l) => (l.id === saved.id ? saved : ids.has(l.id) ? { ...l, topic: saved.topic } : l));
}

/** Phase 22 (C3/C4): a parsed rozkład as the import check list's lines - a topic of several
 * hours as "Temat (2 godz.)", the form the server reads back and the simple rozkład prints. */
export function asLines(topics: { topic: string; hours: number }[]): string {
	return topics.map((x) => (x.hours > 1 ? `${x.topic} (${x.hours} godz.)` : x.topic)).join('\n');
}

/** Hours of one check-list line ("Temat (2 godz.)" → 2, else 1). */
export function lineHours(line: string): number {
	const m = /\((\d{1,2})\s*(godz\.?|godziny|godzin|godzina|h)\)\s*$/i.exec(line.trim());
	return m ? Number(m[1]) : 1;
}

/** Phase 22 (C5): a plan lesson prepared in the studio (`GET /api/programmes/{id}/studio`). */
export interface LessonDesign {
	lesson_id: string;
	design_id: string;
	/** Final documents built, every material still approved ("Gotowa"). */
	ready: boolean;
	/** Phase 22 (D3, reserved): shared with the class in the pupils' module (Phase 23). */
	shared?: boolean;
}

/** The studio design of a topic: one of any of its hours (the studio reuses it from any hour), a
 * shared or ready one first. */
export function topicDesign(hours: Pick<Lesson, 'id'>[], designs: Record<string, LessonDesign>): LessonDesign | null {
	const own = hours.map((h) => designs[h.id]).filter((d): d is LessonDesign => !!d);
	return own.find((d) => d.shared) ?? own.find((d) => d.ready) ?? own[0] ?? null;
}

/** Phase 22 (C5, D3): a topic's status - "Do przygotowania", "Gotowa", and "Udostępniona" only
 * while the pupils' module (`FEATURE_PUPIL_MODULE`, Phase 23) is on. */
export type TopicState = 'todo' | 'ready' | 'shared';

export function topicState(design: LessonDesign | null, pupilModule: boolean): TopicState {
	if (pupilModule && design?.shared) return 'shared';
	return design?.ready ? 'ready' : 'todo';
}

type StepLesson = Pick<Lesson, 'id' | 'seq' | 'date' | 'status'> & { cont?: boolean };

/**
 * Phase 22 (C5, the pilot teacher's prototype: "Następny krok" - "Przygotuj kolejną lekcję"): the first topic
 * still to prepare - its pack not ready, not taught yet (every hour marked done) and, in a plan
 * with dates, not over (its last hour today or later). `null` when every topic is ready.
 */
export function nextTopic<L extends StepLesson>(
	topics: L[][],
	designs: Record<string, LessonDesign>,
	today: string
): L[] | null {
	return (
		topics.find((hours) => {
			if (topicDesign(hours, designs)?.ready) return false;
			if (hours.every((h) => h.status === 'done')) return false;
			const last = hours[hours.length - 1].date;
			return !last || last >= today;
		}) ?? null
	);
}

/** Counters of the class page: topics, topics ready in the studio, lesson hours in the plan, and
 * (Phase 22 D3, shown with the pupils' module) topics shared with the class. */
export function planCounts(
	topics: Pick<Lesson, 'id'>[][],
	designs: Record<string, LessonDesign>
): { topics: number; ready: number; hours: number; shared: number } {
	return {
		topics: topics.length,
		ready: topics.filter((h) => topicDesign(h, designs)?.ready).length,
		hours: topics.reduce((n, h) => n + h.length, 0),
		shared: topics.filter((h) => topicDesign(h, designs)?.shared).length
	};
}
