<script lang="ts">
	import { onMount } from 'svelte';
	import { loadUpdates } from '#lib/curriculum.svelte.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { to } from '#lib/paths.ts';

	/** Phase 10: dashboard notice when a newer podstawa programowa waits for the teacher's review. */
	let count = $state(0);

	onMount(async () => {
		count = (await loadUpdates()).length;
	});
</script>

{#if count}
	<div class="notice warn" role="status">
		<p><strong>{t('curriculum.bannerTitle')}</strong></p>
		<p>{t('curriculum.bannerBody', { n: count })} <a href={to('/curriculum')}>{t('curriculum.bannerLink')}</a></p>
	</div>
{/if}

<style>
	p { margin: 0; }
	p + p { margin-top: 0.25rem; }
</style>
