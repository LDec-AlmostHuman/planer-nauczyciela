/**
 * Status lights of the laptop kit (Phase 15, 2026-11-05) from GET /api/meta/status. Shown only
 * when the portal runs in kit mode (`kit: true`); hosted portals never show them. Pure functions
 * so the rules are unit-tested (tests/kit-status.test.mjs).
 */

export type ModelState = 'ready' | 'loading' | 'down' | 'remote';

export interface KitStatus {
	kit: boolean;
	/** Phase 21: the assistant chosen at the kit's first start (Bielik, or Claude / ChatGPT);
	 * Phase 22: `chat` - the teacher's own ChatGPT or Claude chat (no model, no key). */
	kit_ai?: 'local' | 'cloud' | 'chat';
	db: boolean;
	gateway: boolean;
	provider: string | null;
	model: ModelState;
	model_name: string | null;
	download: { file: string; done: number; total: number } | null;
}

/** ok = green, wait = amber (getting ready), off = red (not working). */
export type Light = 'ok' | 'wait' | 'off';

export interface LightRow {
	/** Translation key suffix: kit.<key>, kit.<key>_<detail>. */
	key: 'portal' | 'db' | 'gateway' | 'model' | 'offline';
	light: Light;
	/** Detail key (e.g. 'downloading') and download percent, when useful. */
	detail?: 'downloading' | 'loading' | 'starting' | 'cloud' | 'chat';
	percent?: number;
}

/** The five lights; `null` status = the portal itself did not answer. */
export function lights(s: KitStatus | null): LightRow[] {
	if (!s) {
		return (['portal', 'db', 'gateway', 'model', 'offline'] as const).map((key) => ({ key, light: 'off' }));
	}
	const model = modelRow(s);
	const local = s.provider === 'openai' || s.provider === 'mock';
	const allOk = s.db && s.gateway && model.light === 'ok' && local;
	// Phase 21: a kit started for Claude / ChatGPT never works offline - no amber "offline" light
	// that would keep the summary at "Przygotowuję Planer…" for good. Phase 22: nor one started for
	// the teacher's own chat.
	if (s.kit_ai === 'cloud' || s.kit_ai === 'chat') {
		return [
			{ key: 'portal', light: 'ok' },
			{ key: 'db', light: s.db ? 'ok' : 'off' },
			{ key: 'gateway', light: s.gateway ? 'ok' : 'off' },
			model
		];
	}
	return [
		{ key: 'portal', light: 'ok' },
		{ key: 'db', light: s.db ? 'ok' : 'off' },
		{ key: 'gateway', light: s.gateway ? 'ok' : 'off' },
		model,
		{ key: 'offline', light: allOk ? 'ok' : 'wait', ...(local ? {} : { detail: 'cloud' as const }) }
	];
}

function modelRow(s: KitStatus): LightRow {
	if (!s.gateway) return { key: 'model', light: 'off' };
	// Phase 22: the teacher's own chat - nothing to load; the gateway builds the prompts.
	if (s.kit_ai === 'chat') return { key: 'model', light: 'ok', detail: 'chat' };
	switch (s.model) {
		case 'ready':
			return { key: 'model', light: 'ok' };
		case 'remote':
			return { key: 'model', light: 'ok', detail: 'cloud' };
		case 'loading':
			return { key: 'model', light: 'wait', detail: 'loading' };
		default:
			if (s.download && s.download.total > 0) {
				const percent = Math.min(99, Math.floor((s.download.done / s.download.total) * 100));
				return { key: 'model', light: 'wait', detail: 'downloading', percent };
			}
			return { key: 'model', light: 'wait', detail: 'starting' };
	}
}

/** Everything green - the laptop can work without internet. */
export function ready(rows: LightRow[]): boolean {
	return rows.every((r) => r.light === 'ok');
}
