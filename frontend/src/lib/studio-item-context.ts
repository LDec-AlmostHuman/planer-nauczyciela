// Phase 09 - context the material card gives to the per-item tools inside the material views,
// so the views keep taking only their content. Getters keep the values reactive.
import { getContext, setContext } from 'svelte';
import type { Material } from './studio-types';

export interface ItemContext {
	readonly designId: string;
	/** The material whose items are shown. */
	readonly material: Material;
	/** All materials of the design, for links between them. */
	readonly materials: Material[];
	readonly disabled: boolean;
	/** Design action (answers with the design view), e.g. item regeneration. */
	run: (method: string, path: string, body?: unknown) => Promise<boolean>;
	/** The material changed (e.g. an item was locked). */
	onsaved: (m: Material) => void;
	onfail: (e: unknown) => void;
}

const KEY = Symbol('studio-item');

export function setItemContext(ctx: ItemContext): void {
	setContext(KEY, ctx);
}

/** Item tools context; undefined outside a material card. */
export function getItemContext(): ItemContext | undefined {
	return getContext<ItemContext | undefined>(KEY);
}
