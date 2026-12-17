// App paths with the optional base prefix (static demo hosted in a sub-folder, e.g. /planer-nauczyciela).
// The normal app runs at the domain root, where `base` is empty and nothing changes.
// 2026-12-17: SvelteKit 3 removed `base` from $app/paths; resolve('/') is the base path plus '/'.
import { resolve } from '$app/paths';

/** The base path ('' at the domain root, e.g. '/planer-nauczyciela' for the static demo). */
export const base: string = resolve('/').replace(/\/$/, '');

/** Internal link or navigation target, prefixed with the base path. */
export function to(path: string): string {
	return `${base}${path}`;
}

/** Route path without the base prefix (for comparisons like "/login"). */
export function routePath(pathname: string): string {
	return base && pathname.startsWith(base) ? pathname.slice(base.length) || '/' : pathname;
}
