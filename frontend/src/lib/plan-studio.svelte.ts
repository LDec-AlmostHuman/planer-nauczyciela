// Phase 22 (C5, the pilot teacher's prototype: "Do przygotowania" / "Gotowa", "Przygotuj kolejną lekcję"):
// the plan's lessons prepared in the studio, shared by the lesson cards and the "Następny krok"
// card. Loaded with the plan; the studio page reloads it when the teacher comes back.
import { goto } from '$app/navigation';
import { api } from './api';
import { to } from './paths';
import type { LessonDesign } from './plan-topics';
import type { Design } from './studio-types';

export const studioStore = $state<{ byLesson: Record<string, LessonDesign>; loaded: boolean }>({
	byLesson: {},
	loaded: false
});

/** Load the studio designs of a plan; without them (no licence, the static demo) none is shown. */
export async function loadStudio(programmeId: string): Promise<void> {
	studioStore.loaded = false;
	studioStore.byLesson = {};
	try {
		const list = await api<LessonDesign[]>('GET', `/api/programmes/${programmeId}/studio`);
		studioStore.byLesson = Object.fromEntries(list.map((d) => [d.lesson_id, d]));
		studioStore.loaded = true;
	} catch {
		// The plan works without the studio statuses.
	}
}

/** Open the studio for a plan lesson: its topic's design, or a new one seeded from the lesson. */
export async function openLessonStudio(lessonId: string): Promise<void> {
	const design = await api<Design>('POST', `/api/studio/from-lesson/${lessonId}`);
	await goto(to(`/studio/${design.id}`));
}
