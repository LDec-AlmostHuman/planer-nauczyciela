<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { focusItem } from '#lib/studio-focus.svelte.ts';
	import { labelIn, usedBy, usesOf } from '#lib/studio-items.ts';
	import type { ItemRef, Material } from '#lib/studio-types.ts';

	/** Links of one item: steps and slides that use it, and (for a step or slide) what it uses. */
	let { material, materials, path }: { material: Material; materials: Material[]; path: string } = $props();

	const users = $derived(usedBy(materials, material.kind, path));
	const uses = $derived(usesOf(material, path));
</script>

{#snippet links(title: string, refs: ItemRef[])}
	<span class="links">
		<span class="muted">{title}</span>
		{#each refs as r, i (`${r.kind}${r.path}`)}
			<span><button type="button" class="link" onclick={() => focusItem(r.kind, r.path)}>{labelIn(materials, r.kind, r.path)}</button>{#if i < refs.length - 1},{/if}</span>
		{/each}
	</span>
{/snippet}

{#if users.length}{@render links(t('studio.usedIn'), users)}{/if}
{#if uses.length}{@render links(t('studio.uses'), uses)}{/if}

<style>
	.links { display: inline-flex; flex-wrap: wrap; gap: 0.1rem 0.35rem; align-items: baseline; font-size: 0.85rem; }
	.link { background: none; border: 0; padding: 0; color: var(--accent); font: inherit; cursor: pointer; text-decoration: underline; }
</style>
