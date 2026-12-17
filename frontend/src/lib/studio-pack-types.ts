// API types for Phase 09 - package consistency (impacts, AI review, checks, version history).
// Re-exported by studio-types.ts. Items are JSON pointers inside a material, e.g. `/tasks/2`.
import type { MaterialKind } from './studio-types';

/** One item of the pack: a material kind and a pointer inside its content. */
export interface ItemRef {
	kind: MaterialKind;
	path: string;
}

/** A place that may need a fix after an edit: linked by a ref, or holding a changed value. */
export interface Impact {
	id: string;
	source: ItemRef;
	target: ItemRef;
	reason: 'linked' | 'value';
	/** Old value for `value` impacts, e.g. "1000". */
	token?: string | null;
	/** New value for `value` impacts, e.g. "1500". */
	replacement?: string | null;
}

export type ReviewSeverity = 'error' | 'warning' | 'suggestion';

export interface ReviewIssue {
	kind?: MaterialKind | null;
	path?: string | null;
	severity: ReviewSeverity;
	message: string;
}

/** Result of the AI review job, stored on the design. */
export interface Review {
	created_at: string;
	issues: ReviewIssue[];
}

/** One deterministic pre-share check; `params` fill the translated message. */
export interface Check {
	level: 'error' | 'warning';
	code: string;
	kind?: MaterialKind | null;
	path?: string | null;
	params: Record<string, string | number | null>;
}

/** GET /api/studio/designs/{id}/checks. */
export interface ChecksResult {
	ok: boolean;
	checks: Check[];
}

export type VersionSource = 'ai' | 'teacher' | 'restore';

/** One saved earlier version of a material or of the proposal (newest first). */
export interface VersionEntry {
	id: string;
	source: VersionSource;
	created_at: string;
}
