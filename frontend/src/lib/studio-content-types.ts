// Material content shapes of the lesson studio (Phase 08; refs added in Phase 09).
// Re-exported by studio-types.ts, so components keep importing from there.
import type { AdaptedContent, CheckQuestion, ExamplesContent } from './studio-full-pack-types';

export interface ScenarioStep {
	/** Phase 17: intro | main | summary (standard Polish scenario); empty in older scenarios. */
	phase?: string;
	minutes: number;
	title: string;
	teacher: string;
	explanation: string;
	expected_answers: string[];
	typical_mistakes: string[];
	help: string[];
	/** Items of other materials used in this step, e.g. `worksheet/tasks/1` (Phase 09). */
	refs?: string[];
}

export interface ScenarioContent {
	objectives: string[];
	/** Phase 17: goals in the pupils' words, methods, forms of work, teaching aids. */
	student_goals?: string[];
	methods?: string[];
	forms?: string[];
	aids?: string[];
	prior_knowledge: string;
	steps: ScenarioStep[];
	closure: string;
}

export interface Slide {
	title: string;
	bullets: string[];
	example?: string | null;
	notes?: string | null;
	/** Items of other materials shown on this slide, e.g. `quiz/variants/0/questions/2` (Phase 09). */
	refs?: string[];
}

export interface PresentationContent {
	slides: Slide[];
}

export type TaskKind = 'worked' | 'guided' | 'independent';

export interface WorksheetTask {
	kind: TaskKind;
	instruction: string;
	steps?: string[];
	hints?: string[];
	answer: string;
	lines: number;
	/** Phase 22 (the pilot teacher's worksheet): part A, B or C; empty in older worksheets. */
	part?: 'A' | 'B' | 'C' | '';
	/** Minutes and points (0: not given). */
	minutes?: number;
	points?: number;
}

export interface WorksheetContent {
	title: string;
	tasks: WorksheetTask[];
}

export interface VademecumContent {
	title: string;
	sections: { title: string; items: { term: string; explanation: string; example?: string | null }[] }[];
}

export interface QuizQuestion {
	text: string;
	kind: 'open' | 'choice' | 'calc';
	options?: string[];
	points: number;
	answer: string;
}

export interface QuizContent {
	title: string;
	minutes: number;
	variants: { name: 'A' | 'B'; questions: QuizQuestion[] }[];
	grading: string;
}

/** Phase 12 (CR-03): one scene of the start animation, played in the browser. */
export interface AnimationScene {
	seconds: number;
	narration: string;
	visual: string;
	on_screen_text: string;
}

/** Phase 12 (CR-03): optional storyboard material, 6-12 scenes, 30-180 seconds in total. */
export interface AnimationContent {
	title: string;
	scenes: AnimationScene[];
}

/** A note section; Phase 22: `text` is the explanation in paragraphs (the pilot teacher's "Teoria"). */
export interface NoteSection {
	title: string;
	text?: string;
	points: string[];
}

/** Phase 21 (the pilot teacher: "Notatka dla ucznia"): what the pupils keep after the lesson; Phase 22: the
 * full study note. */
export interface NoteContent {
	title: string;
	sections: NoteSection[];
	/** The "słowniczek": terms with explanations. */
	terms?: { term: string; explanation: string; example?: string | null }[];
	/** "Zapamiętaj". */
	remember?: string[];
}

/** Phase 21 (the pilot teacher: "Sprawdzian"): groups A/B with points and the grading scale. */
export interface TestContent {
	title: string;
	minutes: number;
	variants: { name: 'A' | 'B'; questions: QuizQuestion[] }[];
	/** Highest grade first; `from_percent` is the lowest share of the points. */
	scale: { grade: string; from_percent: number }[];
}

/** Phase 21 (the pilot teacher: "Bilet wyjścia"): 2-4 prompts, several tickets per page. */
export interface ExitTicketContent {
	title: string;
	prompts: { text: string; kind?: 'open' | 'scale' | 'choice' | ''; options?: string[] }[];
	/** Phase 22 (the pilot teacher's "Powtórka"): "Czy potrafię...?" and one check question. */
	checklist?: string[];
	check?: CheckQuestion | null;
}

/** Phase 21 (the pilot teacher: "Arkusz kalkulacyjny"): first row = column names; "=..." cells are formulas
 * (empty in the pupils' XLSX, filled in the teacher's key). */
export interface SpreadsheetContent {
	title: string;
	tasks: string[];
	sheets: { name: string; rows: string[][] }[];
}

export type MaterialContent =
	| ScenarioContent
	| PresentationContent
	| WorksheetContent
	| VademecumContent
	| QuizContent
	| AnimationContent
	| NoteContent
	| TestContent
	| ExitTicketContent
	| SpreadsheetContent
	| ExamplesContent
	| AdaptedContent;
