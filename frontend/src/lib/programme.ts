// Programme helpers: job progress, outline editing drafts, lesson grouping.
import type { Job, JobStage, MilestoneKind, Programme, Unit } from './types';

export const MILESTONE_KINDS: MilestoneKind[] = ['test', 'project', 'mock_exam', 'presentation'];

/** True while any generation job still waits or runs. */
export function isGenerating(p: Programme | null): boolean {
	return !!p?.jobs.some((j) => j.status === 'queued' || j.status === 'running');
}

/** The job shown as the current stage: the running one, else the next queued one. */
export function currentJob(jobs: Job[]): Job | null {
	return jobs.find((j) => j.status === 'running') ?? jobs.find((j) => j.status === 'queued') ?? null;
}

/**
 * The latest job of every step (stage and unit). 2026-11-10: a rerun adds new jobs, and the old
 * failed ones must not count against the progress or show as failures of the new run.
 */
export function latestJobs(jobs: Job[]): Job[] {
	const latest = new Map<string, Job>();
	for (const j of jobs) latest.set(`${j.stage === 'fill' ? 'lessons' : j.stage}/${j.unit_index ?? ''}`, j);
	return [...latest.values()];
}

/** Units whose latest job of `stage` failed (a later successful run clears the failure). */
export function failedUnits(jobs: Job[], stage: JobStage = 'lessons'): number[] {
	const latest = new Map<number, Job>();
	for (const j of jobs) if (j.stage === stage && j.unit_index !== null) latest.set(j.unit_index, j);
	return [...latest.values()].filter((j) => j.status === 'failed').map((j) => j.unit_index as number);
}

/** Editable form of one outline unit (goals as text, milestone split into kind and title). */
export interface UnitDraft {
	unit: Unit;
	title: string;
	lessons: number;
	goals: string;
	kind: MilestoneKind | 'none';
	msTitle: string;
}

export function toDraft(u: Unit): UnitDraft {
	return {
		unit: u,
		title: u.title,
		lessons: u.lessons,
		goals: u.goals.join('\n'),
		kind: u.milestone?.kind ?? 'none',
		msTitle: u.milestone?.title ?? ''
	};
}

/** Split a textarea into trimmed, non-empty lines. */
export function lines(text: string): string[] {
	return text
		.split('\n')
		.map((l) => l.trim())
		.filter(Boolean);
}

/** Unit as the backend expects it; slot ranges are sent back as received. */
export function fromDraft(d: UnitDraft): Unit {
	return {
		...d.unit,
		title: d.title.trim(),
		lessons: Math.max(1, Math.floor(Number(d.lessons) || 0)),
		goals: lines(d.goals),
		milestone: d.kind === 'none' ? null : { kind: d.kind, title: d.msTitle.trim() }
	};
}
