<script lang="ts">
	import { searchRequirements } from '#lib/curriculum.svelte.ts';
	import { t } from '#lib/i18n/translations.ts';
	import type { CurriculumDocument, CurriculumRequirement } from '#lib/types.ts';
	import ReqOptional from './ReqOptional.svelte';

	/** Phase 10: search the loaded podstawa programowa by code or text; a pick fills code and text. */
	let {
		doc,
		taken,
		disabled,
		onpick,
		fid
	}: {
		doc: CurriculumDocument;
		/** Codes already on the lesson (not offered again). */
		taken: string[];
		disabled: boolean;
		onpick: (r: CurriculumRequirement) => void;
		fid: string;
	} = $props();

	let query = $state('');
	const matches = $derived(searchRequirements(doc, query).filter((r) => !taken.includes(r.code)));

	function pick(r: CurriculumRequirement) {
		onpick(r);
		query = '';
	}
</script>

<div class="field">
	<label for="{fid}-search">{t('plan.reqSearch')}</label>
	<input id="{fid}-search" type="search" bind:value={query} maxlength="100" {disabled} autocomplete="off" />
</div>
{#if query.trim()}
	{#if matches.length}
		<ul class="list">
			{#each matches as r (r.code)}
				<li>
					<span><span class="code">{r.code}</span> <ReqOptional optional={r.optional} /> {r.text}</span>
					<button type="button" class="btn secondary" onclick={() => pick(r)} {disabled}>
						{t('plan.reqPick', { code: r.code })}
					</button>
				</li>
			{/each}
		</ul>
	{:else}
		<p class="muted">{t('plan.reqNoMatch')}</p>
	{/if}
{/if}

<style>
	.list { margin-bottom: 0.75rem; }
	.list li { align-items: center; padding: 0.4rem 0; }
	.list li > span { flex: 1 1 14rem; min-width: 0; overflow-wrap: anywhere; }
	.list .btn { padding: 0.2rem 0.7rem; }
</style>
