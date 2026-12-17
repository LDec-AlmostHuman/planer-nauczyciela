// Static read-only demo build (VITE_STATIC_DEMO=1): no backend. API reads are served from
// recorded JSON files under /demo-data, writes are refused with `demo_readonly`.
// The normal build never contains demo data (it is copied in only by the demo build script).

import { to } from './paths';

export const STATIC_DEMO = import.meta.env.VITE_STATIC_DEMO === '1';

/** Contact shown at the end of every demo page (set at build time: VITE_DEMO_CONTACT). */
export const DEMO_CONTACT: string = import.meta.env.VITE_DEMO_CONTACT ?? '';

/** Contact e-mail of the demo (VITE_DEMO_CONTACT_EMAIL). */
export const DEMO_CONTACT_EMAIL: string = import.meta.env.VITE_DEMO_CONTACT_EMAIL || 'Human@AlmostCyb.org';


/** POST endpoints that only compute and change nothing - answered from recorded files. */
const READ_ONLY_POSTS = ['/api/calendar/preview', '/api/calendar/defaults'];

/** File for an API path in the static demo (query string dropped). */
export function demoFile(path: string): string {
	return to(`/demo-data${path.split('?')[0]}.json`);
}

/** True when the request may be answered from recorded data. */
export function demoReadable(method: string, path: string): boolean {
	return method === 'GET' || (method === 'POST' && READ_ONLY_POSTS.includes(path.split('?')[0]));
}

/** Download link: the real API, or the recorded file in the static demo. */
export function apiHref(path: string): string {
	return STATIC_DEMO ? to(`/demo-data${path}`) : path;
}
