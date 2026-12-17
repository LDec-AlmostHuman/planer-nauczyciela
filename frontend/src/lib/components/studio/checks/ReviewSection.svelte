<script lang="ts">
	import CostConfirm from '#lib/components/ai/CostConfirm.svelte';
	import { CostGate } from '#lib/cost.svelte.ts';
	import { fmtStamp, t } from '#lib/i18n/translations.ts';
	import { focusItem } from '#lib/studio-focus.svelte.ts';
	import { labelIn } from '#lib/studio-items.ts';
	import { severityLabel } from '#lib/studio-pack.ts';
	import type { Design } from '#lib/studio-types.ts';

	/** "Poproś AI o przegląd": queues the review job; its issues are shown with severity badges. */
	let {
		design,
		disabled,
		run
	}: {
		design: Design;
		disabled: boolean;
		run: (method: string, path: string, body?: unknown) => Promise<boolean>;
	} = $props();

	const review = $derived(design.review);
	// Phase 22 (B7): the review is a paid request with an API key - after the tick.
	const cost = new CostGate();
</script>

<div class="review">
	<h3>{t('studio.reviewTitle')}</h3>
	<p class="muted">{t('studio.reviewLead')}</p>
	<CostConfirm gate={cost} {disabled} />
	<button type="button" class="btn secondary" onclick={() => cost.go(() => run('POST', '/review'))} disabled={disabled || !cost.ok}>
		{review ? t('studio.reviewAgain') : t('studio.reviewRun')}
	</button>
	{#if review}
		<p class="muted">{t('studio.reviewFrom', { when: fmtStamp(review.created_at) })}</p>
		{#if !review.issues.length}
			<p class="notice ok">{t('studio.reviewEmpty')}</p>
		{:else}
			<ul class="list">
				{#each review.issues as issue, i (i)}
					<li>
						<span class="badge {issue.severity}">{severityLabel(issue.severity)}</span>
						<span class="text">
							{#if issue.kind}
								<button type="button" class="link" onclick={() => issue.kind && focusItem(issue.kind, issue.path)}>
									{labelIn(design.materials, issue.kind, issue.path)}
								</button>
							{/if}
							{issue.message}
						</span>
					</li>
				{/each}
			</ul>
		{/if}
	{/if}
</div>

<style>
	.review { display: grid; gap: 0.5rem; justify-items: start; margin-top: 1rem; }
	.review > * { margin: 0; }
	h3 { font-size: 0.95rem; }
	.list { justify-self: stretch; }
	.list li { justify-content: flex-start; align-items: baseline; padding: 0.45rem 0; }
	.text { flex: 1 1 240px; min-width: 0; overflow-wrap: anywhere; white-space: pre-line; }
	.badge.error { background: var(--danger-soft); }
	.badge.warning { background: var(--warn-bg); }
	.link { background: none; border: 0; padding: 0; margin-right: 0.35rem; color: var(--accent); font: inherit; font-weight: 550; cursor: pointer; text-decoration: underline; }
</style>
