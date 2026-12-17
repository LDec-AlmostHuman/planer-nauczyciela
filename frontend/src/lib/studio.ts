// Lesson studio helpers: option lists, the wizard draft, job progress, downloads.
import { api } from './api';
import { t, type TKey } from './i18n/translations';
import { MATERIAL_KINDS } from './studio-kinds';
import { methodSetting } from './studio-level';
import { newRoundDraft, roundBody, type RoundDraft } from './student-round';
import type { ClassSummary } from './types';
import type {
	CheckType,
	Design,
	DesignInput,
	Difficulty,
	Equipment,
	ExerciseType,
	KnowledgeLevel,
	MaterialKind,
	MaterialStyle,
	SourcesMode,
	StartMode,
	RoundInput,
	StudioJob,
	TeachingMethod,
	TweakKind
} from './studio-types';

/** The default pack (Phase 21: from the registry of kinds, studio-kinds.ts). */
export { MATERIAL_KINDS };
export const START_MODES: StartMode[] = ['own_idea', 'options', 'with_students'];
export const LEVELS: KnowledgeLevel[] = ['new', 'basics', 'apply', 'revise', 'check'];
/** Phase 24 A (one "Dostosuj" taxonomy, as `domain::studio::taxonomy` in the backend). */
export const CHECKS: CheckType[] = ['none', 'questions', 'kartkowka', 'sprawdzian'];
export const EXERCISES: ExerciseType[] = ['exercises', 'roleplay', 'essay', 'presentation'];
export const DIFFICULTIES: Difficulty[] = ['basic', 'standard', 'advanced'];
/** Phase 21 (the pilot teacher's list); "own" lets the teacher type a method. Phase 24 A: with the former
 * lesson forms - one list, each option once. */
export const METHODS: TeachingMethod[] = [
	'theory_example_practice',
	'problem',
	'project',
	'case_study',
	'discussion_teamwork',
	'debate',
	'workshop',
	'flipped',
	'experiment',
	'text_analysis',
	'game',
	'mixed'
];
export const EQUIPMENT: Equipment[] = ['projector', 'computers', 'internet', 'interactive_board', 'phones_allowed'];
export const TWEAKS: Exclude<TweakKind, 'custom'>[] = ['simpler', 'less', 'more_examples', 'more_guidance', 'change_exercise'];

/** Translation of an option code, e.g. label('level', 'new') -> studio.level_new; unknown codes as given. */
export function label(group: string, code: string): string {
	const key = `studio.${group}_${code}`;
	const text = t(key as TKey);
	return text === key ? code : text;
}

/** Phase 20 (the pilot teacher): older scenarios list equipment codes ("computers, interactive_board") in the
 * teaching aids - shown as labels; other words stay as they are. */
export function plainEquipment(text: string): string {
	return text.replace(/(?<![\w])(interactive_board|phones_allowed|projector|computers)(?![\w])/g, (c) => label('eq', c));
}

/** Download files per material: [file name, label key]. Worksheet, quiz and test also have a
 * key; Phase 21: the spreadsheet comes as two XLSX files (pupils' and the teacher's key). */
export function exportFiles(kind: MaterialKind): { file: string; label: TKey }[] {
	if (kind === 'presentation')
		return [
			{ file: 'presentation.pptx', label: 'studio.dlPptx' },
			{ file: 'presentation.pdf', label: 'studio.dlPdf' },
			{ file: 'presentation.docx', label: 'studio.dlHandout' }
		];
	if (kind === 'spreadsheet')
		return [
			{ file: 'spreadsheet.xlsx', label: 'studio.dlXlsx' },
			{ file: 'spreadsheet-klucz.xlsx', label: 'studio.dlKeyXlsx' }
		];
	const files: { file: string; label: TKey }[] = [{ file: `${kind}.docx`, label: 'studio.dlDocx' }];
	if (kind === 'worksheet' || kind === 'quiz' || kind === 'test')
		files.push({ file: `${kind}-klucz.docx`, label: 'studio.dlKey' });
	return files;
}

/** Class names by id: designs carry only the class id. Missing names fall back to "szybka lekcja". */
export async function classNames(): Promise<Record<string, string>> {
	const list = await api<ClassSummary[]>('GET', '/api/classes').catch(() => [] as ClassSummary[]);
	return Object.fromEntries(list.map((c) => [c.id, c.name]));
}

/** True while any studio job still waits or runs. */
export function isBusy(d: Design | null): boolean {
	return !!d?.jobs.some((j) => j.status === 'queued' || j.status === 'running');
}

/** A studio job's name for the teacher (the progress, Phase 22: the chat panel). */
export function jobName(j: Pick<StudioJob, 'stage' | 'kind'>): string {
	if (j.stage === 'proposal') return t('studio.jobProposal');
	if (j.stage === 'questions') return t('studio.jobQuestions');
	if (j.stage === 'review') return t('studio.jobReview');
	if (j.stage === 'item') return t('studio.jobItem', { name: label('kind', j.kind ?? '') });
	return label('kind', j.kind ?? '');
}

/** The job shown as the current stage: the running one, else the next queued one. */
export function currentStudioJob(jobs: StudioJob[]): StudioJob | null {
	return jobs.find((j) => j.status === 'running') ?? jobs.find((j) => j.status === 'queued') ?? null;
}

/** Material kinds whose latest job failed (a later successful run clears the failure). */
export function failedKinds(jobs: StudioJob[]): MaterialKind[] {
	const latest = new Map<MaterialKind, StudioJob>();
	for (const j of jobs) if (j.stage === 'material' && j.kind) latest.set(j.kind, j);
	return [...latest.values()].filter((j) => j.status === 'failed').map((j) => j.kind as MaterialKind);
}

/** Wizard state of "Nowa lekcja" (steps 1-2), turned into a DesignInput on submit. */
export interface WizardDraft {
	/** Class id, or 'quick' for a lesson without a class. */
	class_id: string;
	/** Phase 21: the year-plan lesson whose topic was chosen (PlanTopicPicker). */
	lesson_id: string | null;
	school_type: string;
	grade: number;
	subject: string;
	students_count: number | null;
	topic: string;
	duration: '45' | '90' | 'own';
	own_minutes: number;
	start_mode: StartMode;
	idea: string;
	source_ids: string[];
	sources_mode: SourcesMode;
	knowledge_level: KnowledgeLevel;
	notes: string;
	check_type: CheckType | 'auto';
	difficulty: Difficulty | 'auto';
	/** Phase 21: a method from the list, `own` (typed in `own_method`) or `auto`. Phase 24 A:
	 * `revision` only at the simple level, where the stage is hidden - it sets the stage. */
	method: TeachingMethod | 'revision' | 'own' | 'auto';
	own_method: string;
	/** Phase 21: the assistant asks a few questions before the first proposal. */
	ask_questions: boolean;
	exercise_types: ExerciseType[];
	/** Phase 27 (the pilot teacher): references to culture and pop culture, only when ticked. */
	culture: boolean;
	pack_scope: MaterialKind[];
	/** Phase 21 (the pilot teacher: "wybierz wzór"): the wzór of each material, the teacher's saved ones first. */
	styles: Record<string, MaterialStyle>;
	/** Student round settings, used only with the "with_students" start (Phase 11). */
	round: RoundDraft;
}

/** A new wizard draft; `styles` are the teacher's saved wzory (Phase 21). */
export function newDraft(styles?: Record<string, Partial<MaterialStyle>>): WizardDraft {
	return {
		class_id: '',
		lesson_id: null,
		school_type: '',
		grade: 1,
		subject: '',
		students_count: null,
		topic: '',
		duration: '45',
		own_minutes: 60,
		start_mode: 'options',
		idea: '',
		source_ids: [],
		sources_mode: 'suggest',
		knowledge_level: 'new',
		notes: '',
		check_type: 'auto',
		difficulty: 'auto',
		method: 'auto',
		own_method: '',
		ask_questions: true,
		exercise_types: [],
		culture: false,
		pack_scope: [...MATERIAL_KINDS],
		styles: Object.fromEntries(Object.entries(styles ?? {}).map(([k, s]) => [k, { preset: s.preset ?? '', note: s.note ?? '' }])),
		round: newRoundDraft()
	};
}

/** Phase 21: the wzór of the chosen materials worth sending (not the usual layout with no words). */
function chosenStyles(d: WizardDraft): Record<string, MaterialStyle> {
	const out: Record<string, MaterialStyle> = {};
	for (const k of d.pack_scope) {
		const s = d.styles[k];
		const preset = s?.preset === 'standard' ? '' : (s?.preset ?? '');
		const note = s?.note.trim() ?? '';
		if (preset || note) out[k] = { preset, note };
	}
	return out;
}

const whole = (v: unknown): number => Math.max(0, Math.floor(Number(v) || 0));

/** Lesson length in minutes chosen in step 1. */
export function draftMinutes(d: WizardDraft): number {
	return d.duration === 'own' ? whole(d.own_minutes) : Number(d.duration);
}

/** True when step 1 has everything the proposal needs. */
export function stepOneReady(d: WizardDraft): boolean {
	const where = d.class_id === 'quick' ? !!(d.school_type && d.subject) : !!d.class_id;
	const minutes = draftMinutes(d);
	return where && !!d.topic.trim() && minutes >= 10 && minutes <= 180;
}

/** Design request as the backend expects it; "auto" choices are left to the assistant. Pass the
 * draft through `visibleDraft` first, so fields the interface level hides keep their defaults. */
export function toDesignInput(d: WizardDraft): DesignInput & { round?: RoundInput; questions?: boolean } {
	const quick = d.class_id === 'quick';
	const idea = d.start_mode === 'own_idea' ? d.idea.trim() : '';
	return {
		class_id: quick ? null : d.class_id,
		lesson_id: quick ? null : d.lesson_id,
		...(quick
			? {
					school_type: d.school_type,
					grade: whole(d.grade),
					subject: d.subject,
					profile: d.students_count
						? { students_count: whole(d.students_count), lesson_minutes: null, equipment: [], needs_note: null }
						: null
				}
			: {}),
		topic: d.topic.trim(),
		duration: draftMinutes(d),
		start_mode: d.start_mode,
		knowledge_level: d.knowledge_level,
		sources_mode: d.sources_mode,
		source_ids: d.source_ids,
		settings: {
			check_type: d.check_type === 'auto' ? undefined : d.check_type,
			difficulty: d.difficulty === 'auto' ? undefined : d.difficulty,
			method: methodSetting(d.method, d.own_method),
			exercise_types: d.exercise_types,
			pack_scope: d.pack_scope,
			styles: chosenStyles(d),
			...(d.culture ? { culture: true } : {})
		},
		notes: [idea, d.notes.trim()].filter(Boolean).join('\n\n'),
		// Phase 21: the students' round already asks what the lesson needs.
		questions: d.ask_questions && d.start_mode !== 'with_students',
		...(d.start_mode === 'with_students' ? { round: roundBody(d.round) } : {})
	};
}

/** Copy of edited material content: string lists trimmed, empty lines dropped. */
export function cleanContent<T>(value: T): T {
	if (Array.isArray(value)) {
		if (value.every((v) => typeof v === 'string'))
			return value.map((v: string) => v.trim()).filter(Boolean) as T;
		return value.map((v) => cleanContent(v)) as T;
	}
	if (value && typeof value === 'object') {
		const out: Record<string, unknown> = {};
		for (const [k, v] of Object.entries(value)) out[k] = k === 'rows' && Array.isArray(v) ? cleanRows(v) : cleanContent(v);
		return out as T;
	}
	return value;
}

/** Phase 21: rows of a spreadsheet keep their empty cells and rows - formulas point at them by
 * column and row; only the empty rows left at the end (a last line break) are dropped. */
function cleanRows(rows: unknown[]): string[][] {
	const out = rows.map((r) => (Array.isArray(r) ? r.map((c) => String(c ?? '').trim()) : []));
	while (out.length && out[out.length - 1].every((c) => !c)) out.pop();
	return out;
}
