// Phase 21 (plan H1, the pilot teacher's nine materials): the one list of material kinds on the page side,
// the same as `domain::studio::kinds` in the backend. The pack picker, the tabs, the default
// pack and the downloads read it; what differs in content stays in each kind's view and editor.
// Phase 22 (the pilot teacher's prototype): who each kind is for, the examples and the adapted
// version, and his "Pakiet lekcji" as the default pack (the quiz became optional).
import type { MaterialKind } from './studio-types';

export interface KindInfo {
	code: MaterialKind;
	/** In the default pack of a new lesson. */
	default: boolean;
	/** Offered for new lessons (the vademecum is kept for older lessons only). */
	offered: boolean;
	/** Made by the assistant; the answer key is built from the other materials instead. */
	generated: boolean;
	/** Behind the multimedia feature (Phase 12, CR-03). */
	multimedia: boolean;
	/** Phase 22: handed to the pupils (their download now, their page later). */
	pupils: boolean;
}

const kind = (code: MaterialKind, more: Partial<KindInfo> = {}): KindInfo => ({
	code,
	default: false,
	offered: true,
	generated: true,
	multimedia: false,
	pupils: true,
	...more
});

/** the pilot teacher's order ("Materiały do przygotowania" 1-9) with the examples after the note and the
 * adapted version after the exit ticket (Phase 22), then the older vademecum and the animation. */
export const KINDS: KindInfo[] = [
	kind('scenario', { default: true, pupils: false }),
	kind('presentation', { default: true }),
	kind('worksheet', { default: true }),
	kind('answer_key', { default: true, generated: false, pupils: false }),
	kind('note', { default: true }),
	kind('examples', { default: true }),
	kind('vademecum', { offered: false }),
	kind('quiz', { pupils: false }),
	kind('test', { pupils: false }),
	kind('spreadsheet'),
	kind('exit_ticket', { default: true }),
	kind('adapted', { default: true }),
	kind('animation', { multimedia: true })
];

/** Every kind, in display order. */
export const ALL_KINDS: MaterialKind[] = KINDS.map((k) => k.code);

/** The default pack of a new lesson. */
export const MATERIAL_KINDS: MaterialKind[] = KINDS.filter((k) => k.default).map((k) => k.code);

/** Kinds the teacher may choose for a new lesson: the animation only while multimedia is on. */
export function packChoices(multimedia: boolean): MaterialKind[] {
	return KINDS.filter((k) => k.offered && (multimedia || !k.multimedia)).map((k) => k.code);
}

/** Phase 22: the pupils get it (scenario, key, quiz and test stay with the teacher). */
export function forPupils(code: string): boolean {
	return KINDS.some((k) => k.code === code && k.pupils);
}

/** Made by the assistant (not built from the other materials). */
export function isGenerated(code: string): boolean {
	return KINDS.some((k) => k.code === code && k.generated);
}

/** Phase 21 (plan H7, the pilot teacher: "wybierz wzór"): the wzór presets of each kind, the usual layout
 * first - the same codes as `PRESETS` in `domain::studio::styles` (a test compares them). */
export const STYLE_PRESETS: Partial<Record<MaterialKind, string[]>> = {
	scenario: ['standard', 'short', 'detailed'],
	presentation: ['standard', 'short', 'visual'],
	worksheet: ['standard', 'practice', 'levels'],
	note: ['standard', 'page', 'glossary', 'notebook'],
	quiz: ['standard', 'closed', 'open'],
	test: ['standard', 'closed', 'exam']
};

/** Longest "Jak ma wyglądać?" text (the backend's `NOTE_MAX`). */
export const STYLE_NOTE_MAX = 600;

/** The materials the answer key is built from (`KEY_SOURCES` in the backend). */
export const KEY_SOURCES: MaterialKind[] = ['worksheet', 'quiz', 'test', 'examples', 'adapted', 'exit_ticket'];
