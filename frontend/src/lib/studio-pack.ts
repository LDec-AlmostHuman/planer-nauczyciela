// Phase 09 - package consistency helpers: material actions, check messages, impact reasons.
import { api } from './api';
import { fmtDate, t, type TKey } from './i18n/translations';
import { label } from './studio';
import { labelIn, parseRef } from './studio-items';
import type { Check, Design, Impact, Material, MaterialKind, VersionEntry } from './studio-types';

/** Phase 09 fields default when missing (designs recorded before Phase 09, e.g. demo data). */
export function withPackDefaults<T extends Material | Design>(x: T): T {
	if ('materials' in x) {
		x.impacts ??= [];
		x.review ??= null;
		x.checks ??= [];
		x.final_at ??= null;
		x.materials.forEach(withPackDefaults);
	} else {
		x.locked ??= false;
		x.locked_items ??= [];
		x.versions ??= 0;
		x.approved ??= false;
		x.doc_error ??= null;
	}
	return x;
}

/** Call a material endpoint that answers with the updated material, e.g. `lock`, `undo`. */
export function materialCall(designId: string, kind: MaterialKind, method: string, sub: string, body?: unknown): Promise<Material> {
	return api<Material>(method, `/api/studio/designs/${designId}/materials/${kind}/${sub}`, body).then(withPackDefaults);
}

/** Saved earlier versions of a material, newest first. */
export function materialVersions(designId: string, kind: MaterialKind): Promise<VersionEntry[]> {
	return api<VersionEntry[]>('GET', `/api/studio/designs/${designId}/materials/${kind}/versions`);
}

/** Translation of a check, a review severity or a version source; unknown codes as given. */
function text(key: string, code: string, params: Record<string, string | number> = {}): string {
	const full = `studio.${key}` as TKey;
	const out = t(full, params);
	return out === full ? code : out;
}

/** Material assumed by checks that may come without a kind. */
const CHECK_KIND: Record<string, MaterialKind> = {
	slide_dense: 'presentation',
	choice_options: 'quiz',
	choice_answer: 'quiz',
	quiz_points_unequal: 'quiz',
	quiz_questions_unequal: 'quiz',
	quiz_groups_same: 'quiz',
	grading_missing: 'quiz',
	vademecum_long: 'vademecum'
};

/** Material and item a check points at (kind and path from the check or its params). */
export function checkTarget(c: Check): { kind: MaterialKind; path: string | null } | null {
	const kind = (c.kind ?? (c.params.kind as MaterialKind | undefined) ?? CHECK_KIND[c.code]) || null;
	if (!kind) return null;
	const path = c.path ?? (typeof c.params.path === 'string' ? c.params.path : null);
	return { kind, path };
}

/** Translated message of a check: kinds become material names, paths and refs item labels. */
export function checkMessage(c: Check, materials: Material[]): string {
	const params: Record<string, string | number> = {};
	for (const [k, v] of Object.entries(c.params)) params[k] = v ?? '';
	const target = checkTarget(c);
	if (typeof params.kind === 'string') params.kind = label('kind', params.kind);
	if (target) params.item = labelIn(materials, target.kind, target.path);
	if (typeof params.ref === 'string') {
		const r = parseRef(params.ref);
		if (r) params.ref = labelIn(materials, r.kind, r.path);
	}
	// Phase 12 (CR-03): a film never checked has its own message; the date reads D.MM.YYYY.
	if (c.code === 'video_unchecked') {
		if (!c.params.checked_on) return text('chk_video_unchecked_never', c.code, params);
		params.checked_on = fmtDate(String(c.params.checked_on));
	}
	return text(`chk_${c.code}`, c.code, params);
}

/** Why an impact was found: the linked item, or the value change "1000 -> 1500". */
export function impactReason(i: Impact, materials: Material[]): string {
	if (i.reason === 'value' && (i.token || i.replacement))
		return t('studio.impactValue', { from: i.token ?? '', to: i.replacement ?? '' });
	return t('studio.impactLinked', { item: labelIn(materials, i.source.kind, i.source.path) });
}

/** "błąd" / "uwaga" / "sugestia". */
export function severityLabel(s: string): string {
	return text(`sev_${s}`, s);
}

/** Who made a version: AI, the teacher, or a restore. */
export function sourceLabel(s: string): string {
	return text(`src_${s}`, s);
}
