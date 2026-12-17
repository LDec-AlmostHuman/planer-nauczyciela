// Phase 23 Stage 3, step A3: the pupils' own versions of a shared lesson, as the API gives them
// (`routes/adapt/versions.rs`, `versions_chat.rs`); the calls are in `versions-api.ts`.
import type { HwKeyItem, HwTask } from './homework';
import type { LearnPrefs } from './pupil-class';

/** How the versions of a lesson stand (the studio's card and the class's list). */
export interface VersionCounts {
	/** Pupils whose profile asks for a version, or who have one. */
	pupils: number;
	working: number;
	chat: number;
	ready: number;
	approved: number;
	/** Failed or never made. */
	todo: number;
}

/** A material as the API gives it. */
export interface KindContent {
	kind: string;
	content: unknown;
}

export interface VersionState {
	/** Also the id of its live progress. */
	id: string;
	status: 'queued' | 'running' | 'paste' | 'done' | 'failed';
	kinds: string[];
	approved_at: string | null;
	/** The needs or the note changed since it was made. */
	outdated: boolean;
	error: string | null;
	chat_error: string | null;
	paused: string | null;
	updated_at: string;
}

export interface PupilVersion {
	number: number;
	needs: string[];
	note: string;
	choices: LearnPrefs | null;
	version: VersionState | null;
	/** Has begun the homework (a lesson: never) - with the tasks they got then. */
	started: boolean;
}

export interface VersionsView {
	topic: string;
	class_id: string;
	shared: boolean;
	kinds: string[];
	/** Made in the teacher's own chat. */
	chat: boolean;
	pupils: PupilVersion[];
}

/** Step A5: the versions of a homework, and the numbers with "więcej czasu". */
export interface HomeworkVersionsView extends VersionsView {
	more_time: number[];
}

/** The words of one task of a version. */
export interface OwnTask {
	n: number;
	instruction: string;
	steps: string[];
	hints: string[];
}

/** A version of a homework beside the class's tasks; the key is of both. */
export interface TasksPage {
	number: number;
	group: string;
	tasks: HwTask[];
	class: HwTask[];
	key: HwKeyItem[];
}

/** One version beside the class's materials, both with their answers. */
export interface VersionPage {
	number: number;
	materials: KindContent[];
	class: KindContent[];
}

export interface VersionsPasted {
	done: number;
	waiting: number;
	list: VersionsView;
}

/** A row's state as the teacher reads it: a finished version is to approve, or approved. */
export type RowState = 'none' | 'queued' | 'running' | 'paste' | 'ready' | 'approved' | 'failed';

export function rowState(v: VersionState | null): RowState {
	if (!v) return 'none';
	if (v.status !== 'done') return v.status;
	return v.approved_at ? 'approved' : 'ready';
}

/** The rows in these states. */
export const inState = (list: PupilVersion[], ...states: RowState[]) =>
	list.filter((p) => states.includes(rowState(p.version)));

/** The parts of "przygotowywane: 2 · do zatwierdzenia: 1", only those above zero. */
export function countParts(c: VersionCounts): ['Working' | 'Chat' | 'Ready' | 'Approved' | 'Todo', number][] {
	const all: ['Working' | 'Chat' | 'Ready' | 'Approved' | 'Todo', number][] = [
		['Working', c.working],
		['Chat', c.chat],
		['Ready', c.ready],
		['Approved', c.approved],
		['Todo', c.todo]
	];
	return all.filter(([, n]) => n > 0);
}
