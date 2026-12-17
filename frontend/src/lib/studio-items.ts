// Phase 09 - items of a material (JSON pointers), readable labels and links between materials.
// A ref is "{kind}{pointer}", e.g. `worksheet/tasks/1`; only scenario steps and slides carry refs.
import { t } from './i18n/translations';
import { label } from './studio';
import { ALL_KINDS } from './studio-media';
import type {
	ItemRef,
	Material,
	MaterialContent,
	MaterialKind,
	NoteContent,
	PresentationContent,
	QuizContent,
	ScenarioContent,
	TestContent,
	VademecumContent
} from './studio-types';

/** Index segments of a pointer as numbers, e.g. `/variants/1/questions/2` -> [1, 2]. */
function indexes(path: string): number[] {
	return path
		.split('/')
		.filter((s) => /^\d+$/.test(s))
		.map(Number);
}

/**
 * Readable label of an item: "Krok 4", "Slajd 6", "Karta pracy, zadanie 2",
 * "Kartkówka, grupa A, pytanie 1", "Vademecum: <term>", "Scena 3" (Phase 12 animation, `/scenes/{i}`).
 * Without a path: the material's name.
 * `content` (of that material) adds the quiz variant name and the vademecum term.
 */
export function itemLabel(kind: string, path?: string | null, content?: MaterialContent | null): string {
	const at = path ? indexes(path) : [];
	if (!at.length) return label('kind', kind);
	const n = at[at.length - 1] + 1;
	switch (kind) {
		case 'scenario':
			return t('studio.itemStep', { n });
		case 'presentation':
			return t('studio.itemSlide', { n });
		case 'worksheet':
			return t('studio.itemTask', { n });
		case 'animation':
			return t('studio.itemScene', { n });
		case 'quiz': {
			const name = (content as QuizContent | null)?.variants?.[at[0]]?.name ?? String.fromCharCode(65 + at[0]);
			return t('studio.itemQuestion', { name, n });
		}
		// Phase 21 (the pilot teacher's nine materials).
		case 'test': {
			const name = (content as TestContent | null)?.variants?.[at[0]]?.name ?? String.fromCharCode(65 + at[0]);
			return t('studio.itemTestQuestion', { name, n });
		}
		case 'note': {
			const title = (content as NoteContent | null)?.sections?.[at[0]]?.title;
			return title ? `${label('kind', kind)}: ${title}` : t('studio.itemSection', { n });
		}
		case 'exit_ticket':
			return t('studio.itemPrompt', { n });
		// Phase 22 (the pilot teacher's prototype).
		case 'examples':
			return t('studio.itemExample', { n });
		case 'adapted':
			return t('studio.itemAdaptedTask', { n });
		case 'vademecum': {
			const term = (content as VademecumContent | null)?.sections?.[at[0]]?.items?.[at[1] ?? -1]?.term;
			return term ? t('studio.itemTerm', { term }) : t('studio.itemTermNo', { s: at[0] + 1, n });
		}
		default:
			return label('kind', kind);
	}
}

/** Label of an item, looking up the content of its material in the design. */
export function labelIn(materials: Material[], kind: string, path?: string | null): string {
	return itemLabel(kind, path, materials.find((m) => m.kind === kind)?.content ?? null);
}

/** Split a ref `worksheet/tasks/1` into kind and pointer; null when the kind is unknown. */
export function parseRef(ref: string): ItemRef | null {
	const cut = ref.indexOf('/');
	if (cut < 1) return null;
	const kind = ref.slice(0, cut) as MaterialKind;
	return ALL_KINDS.includes(kind) ? { kind, path: ref.slice(cut) } : null;
}

/** DOM id of an item, used to scroll to it from checks, impacts and links. */
export function itemAnchor(kind: string, path?: string | null): string {
	return `studio-item-${kind}${(path ?? '').replaceAll('/', '-')}`;
}

/** True when the item (or its whole material) is protected from regeneration. */
export function itemLocked(m: Material, path: string): boolean {
	return m.locked || m.locked_items.includes(path);
}

/** Items carrying refs: scenario steps and slides, as [pointer, refs]. */
function refHolders(m: Material): [string, string[]][] {
	if (m.kind === 'scenario')
		return (m.content as ScenarioContent).steps.map((s, i) => [`/steps/${i}`, s.refs ?? []]);
	if (m.kind === 'presentation')
		return (m.content as PresentationContent).slides.map((s, i) => [`/slides/${i}`, s.refs ?? []]);
	return [];
}

/** Steps and slides that use the item (they list it in their refs). */
export function usedBy(materials: Material[], kind: MaterialKind, path: string): ItemRef[] {
	const ref = `${kind}${path}`;
	return materials.flatMap((m) =>
		refHolders(m)
			.filter(([, refs]) => refs.includes(ref))
			.map(([p]) => ({ kind: m.kind, path: p }))
	);
}

/** Items a step or slide uses (its refs); refs that do not parse are skipped. */
export function usesOf(m: Material, path: string): ItemRef[] {
	const refs = refHolders(m).find(([p]) => p === path)?.[1] ?? [];
	return refs.map(parseRef).filter((r): r is ItemRef => r !== null);
}
