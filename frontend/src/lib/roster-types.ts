// Phase 12 - class roster (CR-01) API types, mirroring the Rust structs.
// COMPLIANCE-REVIEW: CR-01 - student names and needs; only the class's teacher, never sent to AI.

export type NeedCode = 'dyslexia' | 'adhd' | 'hearing' | 'vision' | 'gifted' | 'polish_l2' | 'health' | 'other';
export type SupportLevel = 'none' | 'light' | 'strong';

export interface Student {
	id: string;
	name: string;
	needs: NeedCode[];
	support: SupportLevel;
	ipet: boolean;
	note: string | null;
}

/** Body of POST /api/classes/{id}/students and PUT .../students/{sid}. */
export type StudentInput = Omit<Student, 'id'>;

/** GET /api/classes/{id}/students/profile: anonymous counts only, no names. */
export interface RosterCounts {
	students_count: number;
	needs: { code: NeedCode; count: number }[];
	support: { level: SupportLevel; count: number }[];
	ipet: number;
}
