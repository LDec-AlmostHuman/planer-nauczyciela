// API types for Phase 03 - programme generation (mirror the Rust structs).
import type { LessonStatus, LostSlot, Req } from './plan-types';

export type ProgrammeStatus = 'draft' | 'outline_ready' | 'approved' | 'lessons_ready';
export type MilestoneKind = 'test' | 'project' | 'mock_exam' | 'presentation';
/** Phase 22: `paste` - a studio job waits for the answer from the teacher's own chat. */
export type JobStatus = 'queued' | 'running' | 'done' | 'failed' | 'paste';

export interface Milestone {
	kind: MilestoneKind;
	title: string;
}

export interface Unit {
	index: number;
	title: string;
	lessons: number;
	goals: string[];
	milestone: Milestone | null;
	from_seq: number;
	to_seq: number;
	from_period: number;
	to_period: number;
}

export interface Outline {
	summary: string;
	units: Unit[];
}

// Phase 17: `fill` = the lessons of an imported rozkład (topics kept).
export type JobStage = 'outline' | 'lessons' | 'fill' | 'materials' | 'requirements';

export interface Job {
	id: string;
	stage: JobStage;
	unit_index: number | null;
	status: JobStatus;
	error: string | null;
	/** Phase 22 (B5): why the last pasted answer was not taken (status `paste`). */
	chat_error?: string | null;
}

export interface Programme {
	id: string;
	class_id: string;
	prompt: string;
	status: ProgrammeStatus;
	outline: Outline | null;
	jobs: Job[];
	/** The plan's lessons: the calendar's in its semester, or (Phase 22) the hours of a class
	 * without a timetable. */
	total_slots: number;
	/** Phase 22: the lessons have dates (the class has a timetable); else numbers and hours only. */
	dated?: boolean;
	/** Phase 22 (B5): the plan is prepared in the teacher's own ChatGPT or Claude chat. */
	via_chat?: boolean;
	/** Phase 25 B6: moved onto the new primary text, its lessons lost their requirements - the
	 * plan offers "Przypisz wymagania z nowej podstawy". */
	requirements_dropped?: boolean;
	/** Phase 22: the hours given for a class without a timetable. */
	hours?: number | null;
	/** Phase 10: reserve target (lessons without a topic) and the lost slots; counts via GET .../plan. */
	reserve: number;
	/** 2026-12-11: the largest reserve the outline editor may set - a quarter of the lessons, or
	 * for a plan made from the teacher's hours all but one (absent in older demo data). */
	reserve_max?: number;
	lost_slots: LostSlot[];
	/** Phase 21: the window of the class calendar the plan uses. */
	semester?: Semester;
	/** Phase 21: the teacher's scope and assumptions ("Utwórz nowy rozkład"). */
	brief?: { scope: string; assumptions: string };
	created_at: string;
	updated_at: string;
}

/** Phase 21 (the pilot teacher: "Semestr"): the whole year or one semester. */
export type Semester = 'year' | 'I' | 'II';

/** A period the plan may cover, with its dates and lessons in the class calendar. */
export interface SemesterInfo {
	code: Semester;
	from: string;
	to: string;
	lessons: number;
}

/** Body of "Utwórz nowy rozkład". */
export interface ScopeRequest {
	semester: Semester;
	hours: number;
	scope: string;
	assumptions: string;
	/** Phase 22 (B5): prepare the plan in the teacher's own ChatGPT or Claude chat. */
	via_chat?: boolean;
}

// Phase 07 - set readings (lektury); covers are drawn by the frontend.
export interface Reading {
	code: string;
	title: string;
	author: string;
	/** Year of the first edition. */
	year: number;
}

export interface Lesson {
	id: string;
	seq: number;
	period_index: number;
	/** Phase 22: none in a plan without a timetable, or beyond the calendar's end. */
	date: string | null;
	/** Phase 22 (C3): continues the topic of the lesson before (hour 2..N of a topic). */
	cont: boolean;
	unit_index: number;
	topic: string;
	objectives: string[];
	activities: string;
	homework: string | null;
	/** Set reading (lektura) code from the catalogue, if the lesson works on one. */
	reading: string | null;
	ai_generated: boolean;
	edited: boolean;
	/** Phase 10: status set by the teacher, requirement tags, inserted repeat lesson. */
	status: LessonStatus;
	status_note: string | null;
	requirements: Req[];
	added: boolean;
	/** Phase 16 (the pilot teacher): references to culture and pop culture. */
	culture_refs?: string[];
}

/** Phase 16: the AI's suggestion for a lesson with a new topic (fills the editor, not saved). */
export interface LessonDraft {
	topic: string;
	objectives: string[];
	activities: string;
	homework: string | null;
	reading: string | null;
	requirements: Req[];
	culture_refs: string[];
}

// Phase 05 - unit materials (student pack, plan wynikowy, support part).
export type RequirementLevel = 'konieczne' | 'podstawowe' | 'rozszerzajace' | 'dopelniajace' | 'wykraczajace';

export interface MaterialsTerm {
	term: string;
	definition: string;
}

export interface MaterialsQa {
	question: string;
	answer: string;
}

export interface SupportExercise {
	question: string;
	hint: string;
	answer: string;
	level: 1 | 2 | 3;
}

export type Requirements = Record<RequirementLevel, string[]>;

export interface MaterialsSupport {
	explanation: string;
	worked_example: string;
	diagnostic: MaterialsQa[];
	exercises: SupportExercise[];
	catch_up: string;
}

export interface UnitMaterials {
	summary: string;
	key_terms: MaterialsTerm[];
	exercises: MaterialsQa[];
	requirements: Requirements;
	support: MaterialsSupport;
}

export interface MaterialsItem {
	unit_index: number;
	content: UnitMaterials;
	ai_generated: boolean;
	edited: boolean;
}
