<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { focusItem } from '#lib/studio-focus.svelte.ts';
	import { checkMessage, checkTarget } from '#lib/studio-pack.ts';
	import type { Check, Material } from '#lib/studio-types.ts';

	/** Pre-share checks of one level (errors or warnings), each with "Pokaż" when it has a place. */
	let { title, checks, materials }: { title: string; checks: Check[]; materials: Material[] } = $props();
</script>

{#if checks.length}
	<h3>{title} <span class="badge">{checks.length}</span></h3>
	<ul class="list">
		{#each checks as c, i (i)}
			{@const target = checkTarget(c)}
			<li>
				<span class="text">{checkMessage(c, materials)}</span>
				{#if target}
					<button type="button" class="btn secondary" onclick={() => focusItem(target.kind, target.path)}>{t('studio.show')}</button>
				{/if}
			</li>
		{/each}
	</ul>
{/if}

<style>
	h3 { font-size: 0.95rem; margin: 0.75rem 0 0.25rem; }
	.list li { align-items: center; padding: 0.45rem 0; }
	.text { flex: 1 1 260px; min-width: 0; overflow-wrap: anywhere; }
	.btn { padding: 0.2rem 0.7rem; font-size: 0.85rem; }
</style>
