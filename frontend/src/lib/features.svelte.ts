// Feature flags from GET /api/meta/features, loaded once per page load.
// `student_input` (Phase 11, CR-04) stays off until the lawyer has answered L01/L14.
// Phase 12: `multimedia` (CR-03), `roster` (CR-01) and `grading` (CR-02, needs the roster) - each
// off by default and switched on in the demo stack only, until its compliance review is done.
import { api } from './api';

// Phase 16 (the pilot teacher): `plan_tracking` - lesson statuses, reserve, lost slots, dates and the weekly
// timetable; off by default (schools keep this in their own planner and e-register).
// Phase 22 (D3): `pupil_module` - the pupils' module of Phase 23 ("Udostępniona"), built in its
// Stage 1 - and `homework` (its Stage 2: pupils by register number and PIN) and `adaptation` (its Stage 3: lessons adapted to each number); `pupil_base_url` - the address pupils open the class code's link at, when it is not the
// teacher's (the kit in a classroom: the laptop's address in the school's network).
export type FeatureName = 'student_input' | 'multimedia' | 'roster' | 'grading' | 'plan_tracking' | 'pupil_module' | 'homework' | 'adaptation';
const NAMES: FeatureName[] = ['student_input', 'multimedia', 'roster', 'grading', 'plan_tracking', 'pupil_module', 'homework', 'adaptation'];

export const features = $state<Record<FeatureName, boolean> & { loaded: boolean }>({
	student_input: false,
	multimedia: false,
	roster: false,
	grading: false,
	plan_tracking: false,
	pupil_module: false,
	homework: false,
	adaptation: false,
	loaded: false
});

/** Phase 23: `PUPIL_BASE_URL` of the portal ("" - the teacher's own address). */
export const pupilBase = $state({ url: '' });

let pending: Promise<void> | null = null;

/** Load the flags once; a failed call (or the static demo without a recording) leaves every feature off. */
export function loadFeatures(): Promise<void> {
	pending ??= api<Partial<Record<FeatureName, boolean>> & { pupil_base_url?: string }>('GET', '/api/meta/features')
		.then((f) => {
			for (const n of NAMES) features[n] = f[n] === true;
			pupilBase.url = typeof f.pupil_base_url === 'string' ? f.pupil_base_url : '';
		})
		.catch(() => {
			for (const n of NAMES) features[n] = false;
		})
		.finally(() => {
			features.loaded = true;
		});
	return pending;
}
