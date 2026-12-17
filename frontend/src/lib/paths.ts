// App paths with the optional base prefix (static demo hosted in a sub-folder, e.g. /planer-nauczyciela).
// The normal app runs at the domain root, where `base` is empty and nothing changes.
import { base } from '$app/paths';

/** Internal link or navigation target, prefixed with the base path. */
export function to(path: string): string {
	return `${base}${path}`;
}

/** Route path without the base prefix (for comparisons like "/login"). */
export function routePath(pathname: string): string {
	return base && pathname.startsWith(base) ? pathname.slice(base.length) || '/' : pathname;
}
