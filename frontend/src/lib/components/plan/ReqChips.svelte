<script lang="ts">
	import { t, type TKey } from '#lib/i18n/translations.ts';
	import type { Req } from '#lib/types.ts';

	/** Phase 10: a lesson's requirement tags, read-only, each with its stage. */
	let { reqs }: { reqs: Req[] } = $props();
</script>

{#if reqs.length}
	<!-- Phase 16 (the pilot teacher asked what "etap" means): a heading and plain verbs per requirement. -->
	<p class="muted head">{t('programme.reqHeading')}</p>
	<ul class="reqs" aria-label={t('plan.reqTitle')}>
		{#each reqs as r, i (i)}
			<li>
				{#if r.code}<span class="code">{r.code}</span>{/if}
				<span>{r.text}</span>
				<span class="badge">{t(`plan.chip_${r.stage}` as TKey)}</span>
			</li>
		{/each}
	</ul>
{/if}

<style>
	.reqs { list-style: none; margin: 0 0 0.4rem; padding: 0; display: flex; flex-wrap: wrap; gap: 0.35rem; }
	li {
		display: inline-flex; flex-wrap: wrap; align-items: baseline; gap: 0.3rem; font-size: 0.85rem;
		border: 1px solid var(--border); border-radius: 8px; padding: 0.15rem 0.5rem; overflow-wrap: anywhere;
	}
	.code { font-size: 0.8rem; }
	.head { margin: 0 0 0.25rem; font-size: 0.85rem; }
</style>
