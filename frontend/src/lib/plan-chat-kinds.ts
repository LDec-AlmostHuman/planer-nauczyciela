// 2026-12-11: which of a year plan's jobs waiting for the teacher's chat go in one prompt - the
// server's rule (`routes/plan_chat.rs`, `chosen`): several działy of one kind (their lessons, or
// since today their unit materials) and nothing else. Both kinds may wait at once, so each has its
// own field in the chat's answer: "dzial_2" for a dział's lessons, "materialy_2" for its materials.
// Phase 25 B6 (2026-12-12): "wymagania_2" for the requirements of a plan moved onto the new
// podstawa, a pack of their own.
// No imports, so the rule is tested on its own (`tests/plan-chat-kinds.test.mjs`).

/** A waiting job as far as the prompt cares. */
export type WaitingJob = { stage: string; unit_index: number | null };

/** The pack a job may share a prompt with; `null` for the outline. */
export function packKind(j: WaitingJob): 'lessons' | 'materials' | 'requirements' | null {
	if (j.stage === 'outline' || j.unit_index === null) return null;
	if (j.stage === 'materials' || j.stage === 'requirements') return j.stage;
	return 'lessons';
}

/** Several działy of one kind and nothing else wait: one prompt for all of them. */
export function packable(waiting: WaitingJob[]): boolean {
	const first = waiting.length > 1 ? packKind(waiting[0]) : null;
	return first !== null && waiting.every((j) => packKind(j) === first);
}

const STAGES: Record<string, string> = { dzial: 'lessons', materialy: 'materials', wymagania: 'requirements' };

/** A field of the chat's answer ("dzial_2", "materialy_2", "wymagania_2", "outline") as the job
 * it was for. */
export function codeJob(code: string): WaitingJob {
	const m = /^(dzial|materialy|wymagania)_(\d+)$/.exec(code);
	if (!m) return { stage: 'outline', unit_index: null };
	return { stage: STAGES[m[1]], unit_index: Number(m[2]) };
}
