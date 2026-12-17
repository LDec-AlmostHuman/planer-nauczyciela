// Phase 09 - "go to this item": checks, impacts, review issues and item links ask the materials
// tabs to open a material and scroll to one of its items. The tabs clear the request once handled.
import type { MaterialKind } from './studio-types';

export interface FocusRequest {
	kind: MaterialKind;
	path: string | null;
}

export const studioFocus = $state<{ target: FocusRequest | null }>({ target: null });

/** Open the material's tab and scroll to the item (or to the material when no path). */
export function focusItem(kind: MaterialKind, path?: string | null): void {
	studioFocus.target = { kind, path: path ?? null };
}
