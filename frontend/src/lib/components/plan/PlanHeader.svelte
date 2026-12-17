<script lang="ts">
	import { STATIC_DEMO } from '#lib/demo.ts';
	import { fmtDate, t } from '#lib/i18n/translations.ts';
	import { planAction, planStore } from '#lib/plan.svelte.ts';
	import type { LostSlot } from '#lib/types.ts';

	/** Phase 10 plan header: calendar slots, planned lessons, reserve left and the lost slots. */
	let { programmeId, onfail }: { programmeId: string; onfail: (e: unknown) => void } = $props();

	let busy = $state(false);
	const plan = $derived(planStore.plan);

	async function restore(slot: LostSlot) {
		if (!confirm(t('plan.confirmRestore', { date: fmtDate(slot.date) }))) return;
		busy = true;
		await planAction('DELETE', `/api/programmes/${programmeId}/lost/${slot.date}/${slot.n}`, undefined, onfail);
		busy = false;
	}
</script>

{#if plan}
	<section class="plan" aria-labelledby="plan-head">
		<h3 id="plan-head">{t('plan.headerTitle')}</h3>
		<p>
			{t(plan.dated === false ? 'plan.countsUndated' : 'plan.counts', { slots: plan.slots, lessons: plan.lessons })}
			<span class={plan.free === 0 ? 'badge warn' : 'badge'}>{t('plan.reserveLeft', { n: plan.free })}</span>
		</p>
		<p class="muted">{plan.free === 0 ? t('plan.reserveEmpty') : t('plan.reserveHint')}</p>
		<!-- Phase 22 (C2): numbers without dates, or lessons the calendar has no room for. -->
		{#if plan.dated === false}
			<p class="notice">{t('plan.undatedNote')}</p>
		{:else if plan.beyond}
			<p class="notice warn">{t('plan.beyondNote', { n: plan.beyond })}</p>
		{/if}
		{#if plan.lost.length}
			<h4>{t('plan.lostTitle')}</h4>
			<ul class="list">
				{#each plan.lost as slot (`${slot.date}-${slot.n}`)}
					<li>
						<span>
							<strong>{fmtDate(slot.date)}</strong>
							{#if slot.n > 1}<span class="muted">({t('plan.lostNth', { n: slot.n })})</span>{/if}
							<span class="muted">- {slot.reason || t('plan.lostNoReason')}</span>
						</span>
						{#if !STATIC_DEMO}
							<button type="button" class="btn secondary" onclick={() => restore(slot)} disabled={busy}>
								{t('plan.restore')}
							</button>
						{/if}
					</li>
				{/each}
			</ul>
		{/if}
	</section>
{/if}

<style>
	.plan { border: 1px solid var(--border); border-radius: var(--radius); padding: 0.75rem 1rem; margin-bottom: 1rem; }
	h3 { font-size: 1rem; margin: 0 0 0.35rem; }
	h4 { font-size: 0.9rem; font-weight: 550; margin: 0.5rem 0 0; }
	p { margin: 0 0 0.35rem; }
	.list li { align-items: center; padding: 0.45rem 0; }
	.list .btn { padding: 0.25rem 0.75rem; }
</style>
