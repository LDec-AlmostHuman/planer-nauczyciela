<script lang="ts">
	import VersionsOffer from '#lib/components/versions/VersionsOffer.svelte';
	import { CostGate } from '#lib/cost.svelte.ts';
	import { t } from '#lib/i18n/translations.ts';

	/**
	 * "Zaktualizuj" of a lesson shared with the class. Phase 23 Stage 3 (A3): it makes the versions
	 * of the pupils with ticked needs again, so on a paid key it has the cost's tick of its own.
	 */
	let { pupils, busy, onupdate }: { pupils: number; busy: boolean; onupdate: (versions: boolean) => void } = $props();

	const cost = new CostGate();
</script>

<VersionsOffer {pupils} gate={cost} disabled={busy} />
<div>
	<button type="button" class="btn" disabled={busy} onclick={() => onupdate(cost.ok)}>{t('pupils.update')}</button>
</div>
