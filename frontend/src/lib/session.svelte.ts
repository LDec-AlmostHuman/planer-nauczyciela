// Logged-in user and licence status, shared by all pages.
import { api, ApiError } from './api';
import type { Me } from './types';

export const session = $state<{ me: Me | null; loaded: boolean }>({ me: null, loaded: false });

/** Reload the current user; leaves `me` empty when not logged in. */
export async function loadMe(): Promise<void> {
	try {
		session.me = await api<Me>('GET', '/api/auth/me');
	} catch (e) {
		if (!(e instanceof ApiError && e.status === 401)) throw e;
		session.me = null;
	} finally {
		session.loaded = true;
	}
}
