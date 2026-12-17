// Phase 23 Stage 2, steps H3-H5: homework of a class as the API gives it (`routes/homework/*.rs`)
// and the pure helpers of the teacher's editor - status, the window in the browser's local time,
// adding and removing tasks with their key. No relative imports (tested by tests/homework.test.mjs).

export type TaskKind = 'example' | 'open' | 'choice' | 'calc';
export type HomeworkSource = 'worksheet' | 'quiz' | 'test' | 'exam';

/** One task as the pupil sees it. */
export interface HwTask {
	n: number;
	kind: TaskKind;
	text: string;
	options?: string[];
	points: number;
	steps?: string[];
	hints?: string[];
}

/** The teacher's key of a task; `correct` - the right option of a choice. */
export interface HwKeyItem {
	n: number;
	answer: string;
	correct: number | null;
}

export interface HwVariant {
	name: string;
	tasks: HwTask[];
}

export interface HwKeyVariant {
	name: string;
	items: HwKeyItem[];
}

export interface GradeStep {
	grade: string;
	from_percent: number;
}

/** A homework in the class's list. */
export interface HomeworkItem {
	id: string;
	title: string;
	source: HomeworkSource;
	design_id: string | null;
	opens_at: string | null;
	closes_at: string | null;
	minutes: number | null;
	block_paste: boolean;
	/** Step A5: "Dostosuj do uczniów" and the minutes added for "więcej czasu". */
	adapt: boolean;
	extra_minutes: number | null;
	given_at: string | null;
	started: number;
	submitted: number;
	returned: number;
}

/** One homework with its tasks and key. */
export interface HomeworkView extends HomeworkItem {
	intro: string;
	variants: HwVariant[];
	key: HwKeyVariant[];
	scale: GradeStep[];
	/** A pupil has started: tasks and key stay as they are. */
	locked: boolean;
}

export interface HomeworkList {
	items: HomeworkItem[];
	seats: number;
}

/** A ready pack of the class and what can be given from it. */
export interface HomeworkPack {
	design_id: string;
	topic: string;
	kinds: ('worksheet' | 'quiz' | 'test')[];
	part_c: boolean;
}

export type HomeworkStatus = 'draft' | 'waiting' | 'open' | 'closed';

/** Where a homework stands: a draft, given but not yet open, open, or over. */
export function homeworkStatus(h: Pick<HomeworkItem, 'given_at' | 'opens_at' | 'closes_at'>, now: Date): HomeworkStatus {
	if (!h.given_at || !h.opens_at || !h.closes_at) return 'draft';
	if (now < new Date(h.opens_at)) return 'waiting';
	return now < new Date(h.closes_at) ? 'open' : 'closed';
}

const pad = (n: number) => String(n).padStart(2, '0');

/** An ISO time as the value of an `<input type="datetime-local">` (the browser's local time). */
export function toLocalInput(iso: string | null): string {
	if (!iso) return '';
	const d = new Date(iso);
	if (Number.isNaN(d.getTime())) return '';
	return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}T${pad(d.getHours())}:${pad(d.getMinutes())}`;
}

/** The value of a `datetime-local` input as an ISO time (`null` when empty or invalid). */
export function fromLocalInput(value: string): string | null {
	if (!value) return null;
	const d = new Date(value);
	return Number.isNaN(d.getTime()) ? null : d.toISOString();
}

/** A window to start from: now (to the 5 minutes) until a week later at 22:00. */
export function defaultWindow(now: Date): { opens: string; closes: string } {
	const o = new Date(now);
	o.setSeconds(0, 0);
	o.setMinutes(o.getMinutes() - (o.getMinutes() % 5));
	const c = new Date(o);
	c.setDate(c.getDate() + 7);
	c.setHours(22, 0, 0, 0);
	return { opens: toLocalInput(o.toISOString()), closes: toLocalInput(c.toISOString()) };
}

/** Minutes suggested on top of a limit for "więcej czasu": half of it, to the next 5 (as the API). */
export const suggestedExtra = (minutes: number) => Math.ceil(Math.ceil(minutes / 2) / 5) * 5;

/** Points of a group (examples count nothing). */
export function maxPoints(tasks: HwTask[]): number {
	return tasks.filter((t) => t.kind !== 'example').reduce((s, t) => s + (t.points || 0), 0);
}

/** Number tasks and their key 1, 2, 3... again, keeping each key with its task. */
function renumber(v: HwVariant, k: HwKeyVariant): [HwVariant, HwKeyVariant] {
	const items = v.tasks.map((t) => k.items.find((i) => i.n === t.n) ?? { n: t.n, answer: '', correct: null });
	return [
		{ ...v, tasks: v.tasks.map((t, i) => ({ ...t, n: i + 1 })) },
		{ ...k, items: items.map((it, i) => ({ ...it, n: i + 1 })) }
	];
}

/** A new open task at the end of a group, with an empty key. */
export function addTask(v: HwVariant, k: HwKeyVariant): [HwVariant, HwKeyVariant] {
	const n = v.tasks.length + 1;
	return [
		{ ...v, tasks: [...v.tasks, { n, kind: 'open', text: '', points: 1 }] },
		{ ...k, items: [...k.items, { n, answer: '', correct: null }] }
	];
}

/** Remove task `n` of a group with its key; the rest are numbered again. */
export function removeTask(v: HwVariant, k: HwKeyVariant, n: number): [HwVariant, HwKeyVariant] {
	return renumber({ ...v, tasks: v.tasks.filter((t) => t.n !== n) }, { ...k, items: k.items.filter((i) => i.n !== n) });
}

/** Move task `n` one place up (-1) or down (+1), its key with it. */
export function moveTask(v: HwVariant, k: HwKeyVariant, n: number, by: -1 | 1): [HwVariant, HwKeyVariant] {
	const i = v.tasks.findIndex((t) => t.n === n);
	const j = i + by;
	if (i < 0 || j < 0 || j >= v.tasks.length) return [v, k];
	const tasks = [...v.tasks];
	[tasks[i], tasks[j]] = [tasks[j], tasks[i]];
	return renumber({ ...v, tasks }, k);
}

// Phase 23 Stage 2, step H4: the pupil's side.

export type WorkState = 'todo' | 'started' | 'submitted' | 'returned' | 'missed';

/** A homework in the pupil's list. */
export interface WorkItem {
	id: string;
	title: string;
	source: HomeworkSource;
	closes_at: string | null;
	/** The latest to work until, when started before `closes_at` (later with "więcej czasu"). */
	work_until: string | null;
	minutes: number | null;
	state: WorkState;
	due_at: string | null;
	mark: string | null;
}

/** The teacher's returned grade as the pupil sees it. */
export interface Returned {
	feedback: string | null;
	mark: string | null;
	notes: Record<string, string>;
	points: Record<string, number>;
	checked: { n: number; right: boolean | null; points: number }[];
	max_points: number;
	total: number | null;
}

/** One homework as the pupil sees it: the tasks only once started. */
export interface WorkView extends WorkItem {
	intro: string;
	block_paste: boolean;
	variant: string | null;
	tasks: HwTask[] | null;
	answers: Record<string, string | number>;
	seconds_left: number | null;
	submitted_at: string | null;
	returned: Returned | null;
}

/** Time left as a clock: "4:05", "1:02:03". */
export function fmtLeft(seconds: number): string {
	const s = Math.max(0, Math.floor(seconds));
	const h = Math.floor(s / 3600);
	const m = Math.floor((s % 3600) / 60);
	const r = pad(s % 60);
	return h ? `${h}:${pad(m)}:${r}` : `${m}:${r}`;
}

/** Show a running clock (a time limit, or less than two hours to the deadline); otherwise the date. */
export function showClock(minutes: number | null, secondsLeft: number | null): boolean {
	return secondsLeft !== null && (minutes !== null || secondsLeft < 2 * 3600);
}

/** Numbers of the tasks without an answer (examples need none). */
export function unanswered(tasks: HwTask[], answers: Record<string, string | number>): number[] {
	return tasks
		.filter((t) => t.kind !== 'example')
		.filter((t) => {
			const a = answers[String(t.n)];
			return a === undefined || (typeof a === 'string' && !a.trim());
		})
		.map((t) => t.n);
}

// Phase 23 Stage 2, step H5: the teacher's review.

/** The automatic check of one task. */
export interface CheckedTask {
	n: number;
	right: boolean | null;
	points: number;
}

/** The teacher's grade as it is saved and as the assistant drafts it. */
export interface GradeForm {
	feedback: string;
	mark: string;
	notes: Record<string, string>;
	points: Record<string, number>;
}

/** One pupil's work in the review (answers only once handed in). */
export interface ReviewRow {
	id: string;
	number: number;
	variant: string;
	started_at: string;
	due_at: string;
	submitted_at: string | null;
	answers: Record<string, string | number>;
	checked: CheckedTask[];
	auto_points: number;
	max_points: number;
	draft: (GradeForm & { total: number; mark: string | null }) | null;
	feedback: string | null;
	mark: string | null;
	task_notes: { notes: Record<string, string>; points: Record<string, number>; total: number } | null;
	returned_at: string | null;
	/** Step A5: the pupil's own version of the tasks; `null` - the class's. */
	own_tasks: HwTask[] | null;
}

export interface Review {
	items: ReviewRow[];
	missing: number[];
	chat: boolean;
	scale: GradeStep[];
}

const letter = (i: number) => String.fromCharCode(97 + Math.min(i, 25));

/** The pupil's answer as text: a choice as "b) option". */
export function answerText(task: HwTask, answer: string | number | undefined): string {
	if (typeof answer === 'number') return task.options?.[answer] !== undefined ? `${letter(answer)}) ${task.options[answer]}` : '';
	return (answer ?? '').trim();
}

/** The key as text: a choice's right option written out. */
export function keyText(task: HwTask, item: HwKeyItem | undefined): string {
	if (!item) return '';
	if (task.kind === 'choice' && item.correct !== null && task.options?.[item.correct] !== undefined) {
		return `${letter(item.correct)}) ${task.options[item.correct]}`;
	}
	return item.answer.trim();
}

/** A mark from the scale (the highest grade first), as the server gives it. */
export function gradeFor(scale: GradeStep[], points: number, max: number): string | null {
	if (!max || !scale.length) return null;
	const percent = Math.floor((points * 100) / max);
	return scale.find((s) => percent >= s.from_percent)?.grade ?? null;
}

/** The form to start from: the saved grade, else the assistant's draft, else the automatic check. */
export function formFrom(row: ReviewRow): { form: GradeForm; from: 'saved' | 'draft' | 'auto' } {
	if (row.task_notes || row.feedback || row.mark) {
		return {
			from: 'saved',
			form: {
				feedback: row.feedback ?? '',
				mark: row.mark ?? '',
				notes: { ...(row.task_notes?.notes ?? {}) },
				points: { ...(row.task_notes?.points ?? {}) }
			}
		};
	}
	if (row.draft) {
		const d = row.draft;
		return { from: 'draft', form: { feedback: d.feedback, mark: d.mark ?? '', notes: { ...d.notes }, points: { ...d.points } } };
	}
	return { from: 'auto', form: { feedback: '', mark: '', notes: {}, points: {} } };
}

/** Points of one task: the teacher's, else the automatic check's, else none yet. */
export function taskPoints(n: number, form: GradeForm, checked: CheckedTask[]): number | null {
	const given = form.points[String(n)];
	if (given !== undefined) return given;
	const auto = checked.find((c) => c.n === n);
	return auto && auto.right !== null ? auto.points : null;
}

/** The work's points as the form stands (tasks without points count 0). */
export function formTotal(tasks: HwTask[], form: GradeForm, checked: CheckedTask[]): number {
	return tasks.filter((t) => t.kind !== 'example').reduce((sum, t) => sum + (taskPoints(t.n, form, checked) ?? 0), 0);
}

/** Open tasks the teacher has not given points yet. */
export function ungraded(tasks: HwTask[], form: GradeForm, checked: CheckedTask[]): number[] {
	return tasks.filter((t) => t.kind !== 'example' && taskPoints(t.n, form, checked) === null).map((t) => t.n);
}
