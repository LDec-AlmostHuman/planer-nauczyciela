// API types for Phase 08 - lesson studio (mirror the Rust structs).
import type { JobStatus } from './programme-types';
import type { MaterialContent } from './studio-content-types';
import type { Check, Impact, Review } from './studio-pack-types';
import type { Round, StudentInput } from './student-round-types';

export type * from './studio-content-types';
export type * from './studio-pack-types';
export type * from './studio-full-pack-types';
export type * from './student-round-types';

/** `collecting`: waiting for the students' answers (Phase 11), no AI job yet.
 * `questions` (Phase 21): waiting for the teacher's answers to the assistant's questions. */
export type DesignStatus = 'collecting' | 'questions' | 'draft' | 'proposed' | 'approved' | 'materials_ready';
export type StartMode = 'own_idea' | 'options' | 'with_students';
export type KnowledgeLevel = 'new' | 'basics' | 'apply' | 'revise' | 'check';
export type SourcesMode = 'only_mine' | 'suggest';
/** Phase 24 A (one "Dostosuj" taxonomy, backend `domain::studio::taxonomy`): the knowledge check
 * and what pupils produce; workshops, debates, simulation games and projects are methods. */
export type CheckType = 'none' | 'questions' | 'kartkowka' | 'sprawdzian';
export type ExerciseType = 'exercises' | 'roleplay' | 'essay' | 'presentation';
/** `animation` (Phase 12, CR-03) only when chosen and the multimedia feature is on. Phase 21
 * (the pilot teacher's nine materials): the answer key (built, never stored), the pupils' note, the test,
 * the exit ticket and the spreadsheet; the order and flags live in studio-kinds.ts. */
export type MaterialKind =
	| 'scenario'
	| 'presentation'
	| 'worksheet'
	| 'answer_key'
	| 'note'
	| 'examples'
	| 'vademecum'
	| 'quiz'
	| 'test'
	| 'spreadsheet'
	| 'exit_ticket'
	| 'adapted'
	| 'animation';
export type TweakKind = 'simpler' | 'less' | 'more_examples' | 'more_guidance' | 'change_exercise' | 'custom';
export type Equipment = 'projector' | 'computers' | 'internet' | 'interactive_board' | 'phones_allowed';
/** Phase 20 (the pilot teacher: the worksheet was too easy for 18-19-year-olds); `auto` = the class's age decides.
 * Phase 21: the pilot teacher's three levels; older designs may still carry `easier` / `harder`. */
export type Difficulty = 'basic' | 'standard' | 'advanced';
/** Phase 21 (the pilot teacher): the teaching method list; the teacher can also type an own method.
 * Phase 24 A: the former lesson forms joined it - one list for how the lesson is organised. */
export type TeachingMethod =
	| 'theory_example_practice'
	| 'problem'
	| 'project'
	| 'case_study'
	| 'discussion_teamwork'
	| 'debate'
	| 'workshop'
	| 'flipped'
	| 'experiment'
	| 'text_analysis'
	| 'game'
	| 'mixed';

export interface DesignSettings {
	check_type?: CheckType;
	exercise_types: ExerciseType[];
	pack_scope: MaterialKind[];
	difficulty?: Difficulty | 'easier' | 'harder';
	/** A `TeachingMethod` code or the teacher's own method as text. */
	method?: string;
	/** Phase 21 (the pilot teacher: "wybierz wzór"): the wzór of each material, by kind. */
	styles?: Record<string, MaterialStyle>;
	/** Phase 27 (the pilot teacher): references to culture only when ticked (or asked for in words). */
	culture?: boolean;
}

/** Phase 21: a preset (studio-kinds.ts `STYLE_PRESETS`; empty = the usual layout) and "Jak ma
 * wyglądać?" in the teacher's words. */
export interface MaterialStyle {
	preset: string;
	note: string;
}

/** Body of POST /api/studio/designs. Quick lessons (no class) carry their own school context. */
export interface DesignInput {
	class_id: string | null;
	lesson_id?: string | null;
	school_type?: string | null;
	grade?: number | null;
	subject?: string | null;
	/** Quick lessons only; a class lesson uses the class's own studio profile. */
	profile?: ClassProfile | null;
	topic: string;
	duration: number;
	start_mode: StartMode;
	knowledge_level: KnowledgeLevel;
	sources_mode: SourcesMode;
	source_ids: string[];
	settings: DesignSettings;
	notes: string;
	/** Summary of the students' answers (Phase 11), set when the proposal was asked for. */
	student_input?: StudentInput | null;
	/** Phase 21: the assistant's questions and the teacher's answers (empty = skipped). */
	clarifications?: Clarification[];
}

/** Phase 21: one question asked before the proposal, and the teacher's answer. */
export interface Clarification {
	question: string;
	answer: string;
}

export interface Phase {
	name: string;
	minutes: number;
	teacher: string;
	students: string;
	materials: string[];
}

export interface Proposal {
	title: string;
	goal: string;
	success_criteria: string[];
	requirements: { code?: string | null; text: string }[];
	form: string;
	form_reason: string;
	phases: Phase[];
	adaptations: { need: string; reaction: string }[];
	exercises: { kind: string; title: string; description: string }[];
	/** Phase 16 (the pilot teacher): references to culture and pop culture. */
	culture_refs?: string[];
	/** Phase 25 B3: texts of the podstawa's reading lists the lesson works on (at most two). */
	readings?: { code: string; text: string; obligatory: boolean }[];
	animation_script?: string | null;
	pack_scope: MaterialKind[];
	provenance: { item: string; source: string }[];
	warnings: string[];
}

export interface StudioJob {
	id: string;
	/** `item` replaces one item of a material, `review` is the AI review of the pack (Phase 09). */
	stage: 'proposal' | 'material' | 'item' | 'review' | 'questions';
	/** Material kind for `material` and `item` jobs. */
	kind: MaterialKind | null;
	status: JobStatus;
	error: string | null;
	/** Phase 22: why the last answer pasted from the chat was not taken. */
	chat_error?: string | null;
}

export interface Material {
	kind: MaterialKind;
	content: MaterialContent;
	ai_generated: boolean;
	edited: boolean;
	/** Locked materials are never overwritten when the pack is generated again (Phase 09). */
	locked: boolean;
	/** JSON pointers of locked items, e.g. `/tasks/2`. */
	locked_items: string[];
	/** Number of saved earlier versions (0 disables "Cofnij"). */
	versions: number;
	/** Phase 21: approved by the teacher; any later change makes it a draft again. */
	approved: boolean;
	/** Phase 21: the file of the material that could not be built after its last change. */
	doc_error: { file: string; detail: string } | null;
}

/** A design as listed by GET /api/studio/designs (no jobs or materials). */
export interface DesignSummary extends DesignInput {
	id: string;
	teacher_id: string;
	status: DesignStatus;
	proposal: Proposal | null;
	variants: Proposal[];
	created_at: string;
	updated_at: string;
}

/** Full design view: the design with its jobs and materials. */
export interface Design extends DesignSummary {
	jobs: StudioJob[];
	materials: Material[];
	busy: boolean;
	/** Places that may need a fix after the last edits (Phase 09). */
	impacts: Impact[];
	/** Latest AI review of the pack, if one was asked for. */
	review: Review | null;
	/** Student round of a "with students" design (Phase 11). */
	round?: Round | null;
	/** Phase 21: the pre-share checks of the pack as it is now (each material shows its own). */
	checks: Check[];
	/** Phase 21: when "Generuj dokumenty końcowe" last built the whole pack. */
	final_at: string | null;
	/** Phase 22: prepared in the teacher's own ChatGPT or Claude chat. */
	via_chat?: boolean;
	/** Phase 27: the teacher's other lessons the assistant works on first. */
	ahead?: { design_id: string; topic: string; jobs: number }[];
}

export interface TeacherSource {
	id: string;
	title: string;
	kind: 'text' | 'file' | 'link';
	url: string | null;
	file_name: string | null;
	chars: number;
	created_at: string;
	/** Phase 12 (CR-03): film details of a link source; the portal never fetches or embeds it. */
	video?: Video | null;
	/** Phase 27: subjects of the lessons it was used in. */
	subjects?: string[];
}

/** Film details: times in whole seconds, `checked_on` the date availability was last checked. */
export interface Video {
	duration_seconds: number | null;
	start: number | null;
	end: number | null;
	checked_on: string | null;
}

/** Anonymous class profile: no student names, only what lesson design needs. */
export interface ClassProfile {
	students_count: number | null;
	lesson_minutes: number | null;
	equipment: Equipment[];
	needs_note: string | null;
	/** Phase 16: class profile code, extended scope, homework. */
	profile_kind?: string | null;
	extended?: boolean;
	homework?: boolean;
}
