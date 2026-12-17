// Phase 21: the signed-in user's interface level (simple / standard / advanced).
import { api } from './api';
import { STATIC_DEMO } from './demo';
import { session } from './session.svelte';
import type { UiLevel } from './types';

/** The current user's level; `simple` until the user is known. */
export function uiLevel(): UiLevel {
	return session.me?.user.ui_level ?? 'simple';
}

/** Switch the level at once and keep it on the server; restored when saving fails. The static
 * demo keeps it only in the open page. */
export async function setUiLevel(level: UiLevel): Promise<void> {
	const me = session.me;
	if (!me) return;
	const before = me.user.ui_level;
	me.user.ui_level = level;
	if (STATIC_DEMO) return;
	try {
		await api('PUT', '/api/auth/ui-level', { level });
	} catch (e) {
		me.user.ui_level = before;
		throw e;
	}
}
