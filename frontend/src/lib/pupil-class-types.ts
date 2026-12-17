// Phase 23 Stage 1: the pupils' module as the API gives it - the pupils' public pages
// (`routes/public_class.rs`), the class's card "Uczniowie" (`routes/pupils.rs`) and a design's
// sharing (`routes/studio/share.rs`). Nothing here is about a pupil, except what a signed-in
// register number has (Stages 2 and 3).
import type { LearnPrefs } from './pupil-class';
import type { VersionCounts } from './versions';

/** A lesson in the class's list (pupils' page). */
export interface PublicLessonItem {
	id: string;
	topic: string;
	date: string | null;
	kinds: string[];
}

/** The pupils' page of a class: no teacher or school, only the class. */
export interface PublicClass {
	name: string;
	subject: string;
	subject_name: string | null;
	meeting_url: string | null;
	lessons: PublicLessonItem[];
	/** Phase 23 Stage 2: homework is on - the pupils sign in with number and PIN. */
	homework?: boolean;
	/** Phase 23 Stage 3: a signed-in pupil's settings are kept with their number. */
	adapts?: boolean;
}

/** Phase 23 Stage 2: the class's register numbers, and new PINs for slips (shown once). */
export interface SeatsView {
	numbers: { number: number }[];
	slips: { number: number; pin: string }[];
}

/** Phase 23 Stage 2: the signed-in pupil - a register number, never a name. */
export interface PupilMe {
	number: number;
	/** Phase 23 Stage 3: "Jak chcesz się uczyć?" is kept with the number. */
	adapts?: boolean;
	/** The settings to start with; `null` - keep the device's. */
	learn?: LearnPrefs | null;
}

/** One shared lesson: its pupils' materials as shared (teacher's fields removed). */
export interface PublicLesson {
	topic: string;
	date: string | null;
	materials: { kind: string; content: unknown }[];
	/** Phase 23 Stage 3: the pupil may sign in here too (number and PIN). */
	adapts?: boolean;
	/** The signed-in pupil's number these materials are for; `null` - the class's. */
	pupil?: number | null;
	/** They are the pupil's own version, approved by the teacher. */
	own?: boolean;
}

/** The class's code as the teacher sees it. */
export interface ClassCodeView {
	/** "ABCD-EFGH". */
	code: string;
	active: boolean;
	/** Lets pupils in now (on and not expired). */
	open: boolean;
	expires_at: string | null;
	meeting_url: string | null;
	renewed_at: string;
}

/** A lesson shared with the class, as the teacher sees it. */
export interface SharedLessonView {
	design_id: string;
	topic: string;
	shared_at: string;
	/** Times pupils opened it - a count only. */
	opens: number;
	seq: number | null;
	date: string | null;
	/** The pack changed since it was shared: "Zaktualizuj". */
	changed: boolean;
	/** Phase 23 Stage 3: the pupils' own versions (`null` - adapting is off). */
	versions?: VersionCounts | null;
}

/** The class's card "Uczniowie". */
export interface PupilsView {
	code: ClassCodeView | null;
	lessons: SharedLessonView[];
}

/** A design's sharing ("Udostępnij uczniom" in the studio). */
export interface ShareView {
	shared_at: string | null;
	opens: number;
	changed: boolean;
	/** A final pack of a class: it can be shared now. */
	ready: boolean;
	/** The class's code while it lets pupils in ("Zobacz u ucznia"). */
	code: string | null;
	/** Phase 23 Stage 3: the pupils' own versions - before sharing, how many will be made. */
	versions?: VersionCounts | null;
}
