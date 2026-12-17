// Phase 27 (the pilot teacher's test 3: "poprosiłem o poprawkę … nic się nie zmieniło"): what is different in
// the proposal after "Popraw", named by its parts, so the teacher sees at once where to look. No
// imports of values, so it is tested on its own (`tests/studio-changes.test.mjs`).
import type { MaterialKind, Proposal } from './studio-types';

/** Parts of the proposal in the order of the page, with the label of each (`studio.*`). */
const PARTS = [
	['title', 'proposalName'],
	['goal', 'goal'],
	['success_criteria', 'criteria'],
	['requirements', 'requirements'],
	['form', 'form'],
	['phases', 'phases'],
	['adaptations', 'adaptations'],
	['exercises', 'exercises'],
	['culture_refs', 'cultureRefs'],
	['animation_script', 'animationScript']
] as const;

export type PartLabel = (typeof PARTS)[number][1];

export interface Changes {
	parts: PartLabel[];
	/** Materials new in the pack. */
	added: MaterialKind[];
	/** Materials no longer in the pack. */
	removed: MaterialKind[];
}

const same = (a: unknown, b: unknown) => JSON.stringify(a ?? null) === JSON.stringify(b ?? null);
/** An empty list and no list are the same nothing. */
const norm = (v: unknown) => (v === '' || (Array.isArray(v) && !v.length) ? null : v);

export function proposalChanges(before: Proposal, after: Proposal): Changes {
	return {
		parts: PARTS.filter(([k]) => !same(norm(before[k]), norm(after[k]))).map(([, l]) => l),
		added: after.pack_scope.filter((k) => !before.pack_scope.includes(k)),
		removed: before.pack_scope.filter((k) => !after.pack_scope.includes(k))
	};
}

export function hasChanges(c: Changes): boolean {
	return !!(c.parts.length || c.added.length || c.removed.length);
}
