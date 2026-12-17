// Phase 10 - the class page's year plan: plan counts and lessons shared by the lessons view, the
// plan header, the lesson actions and the requirement map. Every action answering with State
// replaces both in place; `revision` tells the map to reload, `reflows` tells the programme panel
// that lessons moved (unit ranges in the outline were recomputed).
import { tick, untrack } from 'svelte';
import { api } from './api';
import { STATIC_DEMO } from './demo';
import type { Lesson, Plan, PlanState, Programme } from './types';

export const planStore = $state<{
	plan: Plan | null;
	lessons: Lesson[] | null;
	revision: number;
	reflows: number;
}>({ plan: null, lessons: null, revision: 0, reflows: 0 });

/** Load the plan and all lessons of a programme (clears what another class left behind). */
export async function loadPlan(p: Programme): Promise<void> {
	planStore.plan = null;
	planStore.lessons = null;
	try {
		const s = await api<PlanState>('GET', `/api/programmes/${p.id}/plan`);
		planStore.plan = s.plan;
		planStore.lessons = s.lessons;
	} catch (e) {
		if (!STATIC_DEMO) throw e;
		// Demo data recorded before Phase 10 has no plan file: lessons only, no plan header.
		planStore.plan = null;
		planStore.lessons = await api<Lesson[]>('GET', `/api/programmes/${p.id}/lessons`);
	}
}

/** Take a State answer: plan and lessons replaced, map and outline told to refresh. */
export function applyState(s: PlanState): void {
	planStore.plan = s.plan;
	planStore.lessons = s.lessons;
	planStore.revision++;
	planStore.reflows++;
}

/** Take one saved lesson (edit or status change); dates do not move. */
export function replaceLesson(updated: Lesson): void {
	if (planStore.lessons) planStore.lessons = planStore.lessons.map((l) => (l.id === updated.id ? updated : l));
	planStore.revision++;
}

/**
 * Call `cb` after every reflowing action (lessons moved, unit ranges recomputed on the server).
 * Must be called while a component initialises (it registers an effect).
 */
export function onReflow(cb: () => void): void {
	let seen = untrack(() => planStore.reflows);
	$effect(() => {
		const n = planStore.reflows;
		if (n === seen) return;
		seen = n;
		untrack(cb);
	});
}

/** Run an action that answers with State; returns false (after `onfail`) on failure. */
export async function planAction(
	method: string,
	path: string,
	body: unknown,
	onfail: (e: unknown) => void
): Promise<boolean> {
	try {
		applyState(await api<PlanState>(method, path, body));
		return true;
	} catch (e) {
		onfail(e);
		return false;
	}
}

/** Today as YYYY-MM-DD in local time. */
export function todayIso(): string {
	const d = new Date();
	const p = (n: number) => String(n).padStart(2, '0');
	return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}`;
}

/** A lesson whose date has passed but whose status was never filled in. */
export function needsStatus(l: Lesson, today: string): boolean {
	return (l.status ?? 'planned') === 'planned' && !!l.date && l.date < today;
}

/** Anchor id of a lesson card (also used in links from the map and curriculum updates). */
export function lessonAnchor(seq: number): string {
	return `lesson-no-${seq}`;
}

/** Scroll to a lesson card once it is rendered. */
export async function focusLesson(seq: number): Promise<void> {
	await tick();
	document.getElementById(lessonAnchor(seq))?.scrollIntoView({ behavior: 'smooth', block: 'center' });
}

/** Lesson number from a `#lesson-no-N` location hash, if any. */
export function hashLesson(hash: string): number | null {
	const m = /^#lesson-no-(\d+)$/.exec(hash);
	return m ? Number(m[1]) : null;
}
