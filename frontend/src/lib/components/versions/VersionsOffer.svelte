<script lang="ts">
	import CostConfirm from '#lib/components/ai/CostConfirm.svelte';
	import type { CostGate } from '#lib/cost.svelte.ts';
	import { t } from '#lib/i18n/translations.ts';

	/**
	 * Phase 23 Stage 3, step A3: said next to "Udostępnij uczniom" and "Zaktualizuj" - sharing also
	 * makes the versions of the pupils with ticked needs. On a paid key they need the cost's tick;
	 * without it only the lesson is shared. `free`: this lesson is made in the teacher's own chat.
	 */
	let {
		pupils,
		gate,
		free = false,
		disabled = false
	}: { pupils: number; gate: CostGate; free?: boolean; disabled?: boolean } = $props();
</script>

{#if pupils}
	<p class="muted">{t(pupils === 1 ? 'versions.willMake_one' : 'versions.willMake', { n: pupils })} {t('versions.willMakeThen')}</p>
	{#if gate.who && !free}
		<CostConfirm {gate} {disabled} />
		<small class="muted">{t('versions.costSkip')}</small>
	{/if}
{/if}

<style>
	p { margin: 0; }
</style>
