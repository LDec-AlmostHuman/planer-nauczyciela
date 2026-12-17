<script lang="ts">
	import { t, type TKey } from '#lib/i18n/translations.ts';
	import { focusLesson, lessonAnchor } from '#lib/plan.svelte.ts';
	import { REQ_STAGES, type RequirementMapItem, type ReqStage } from '#lib/types.ts';

	/** One requirement of the map: its three stages with lesson links, done marks and gaps. */
	let { item, missing }: { item: RequirementMapItem; missing: ReqStage[] } = $props();

	const stageLabel = (s: ReqStage) => t(`plan.stage_${s}` as TKey);

	function go(e: MouseEvent, seq: number) {
		e.preventDefault();
		focusLesson(seq);
	}
</script>

<li class="item">
	<p class="head">
		{#if item.code}<span class="code">{item.code}</span>{/if}
		{#if item.official}<span class="badge">{t('plan.official')}</span>{/if}
		<span>{item.text}</span>
	</p>
	{#if missing.length}
		<p class="gaps">
			{#each missing as m (m)}
				<span class="badge warn">{t(`plan.gap_${m}` as TKey)}</span>
			{/each}
		</p>
	{/if}
	<div class="stages">
		{#each REQ_STAGES as s (s)}
			<div class="stage">
				<p class="muted">
					{stageLabel(s)}
					{#if item.done?.[s]}<span class="badge">{t('plan.stageDone')}</span>{/if}
				</p>
				{#if item[s].length}
					<p class="links">
						{#each item[s] as seq (seq)}
							<a href="#{lessonAnchor(seq)}" aria-label={t('plan.lessonLink', { n: seq })} onclick={(e) => go(e, seq)}>{seq}</a>
						{/each}
					</p>
				{:else}
					<p class="muted">{t('plan.mapNone')}</p>
				{/if}
			</div>
		{/each}
	</div>
</li>

<style>
	.item { padding: 0.7rem 0; border-bottom: 1px solid var(--border); }
	.item:last-child { border-bottom: none; }
	p { margin: 0 0 0.3rem; }
	.head { display: flex; flex-wrap: wrap; gap: 0.4rem; align-items: baseline; overflow-wrap: anywhere; }
	.gaps { display: flex; flex-wrap: wrap; gap: 0.3rem; }
	.stages { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 0.75rem; }
	.links { display: flex; flex-wrap: wrap; gap: 0.25rem 0.6rem; }
	@media (max-width: 600px) {
		.stages { grid-template-columns: 1fr; gap: 0.2rem; }
		.stage { display: flex; flex-wrap: wrap; gap: 0 0.6rem; }
	}
</style>
