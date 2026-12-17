<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';

	// Demo only: the showcase class carries fictional student names; real classes never do.
	let { names }: { names: string[] } = $props();
</script>

<section class="card">
	<h2>{t('classes.demoRosterTitle')}</h2>
	<ol class="roster">
		{#each names as name, i (i)}
			<li>{name}</li>
		{/each}
	</ol>
	<p class="muted note">{t('classes.demoRosterNote')}</p>
</section>

<style>
	.roster { columns: 13rem; column-gap: 2rem; margin: 0 0 0.75rem; padding-left: 2rem; }
	.roster li { break-inside: avoid; padding: 0.1rem 0; }
	.note { margin: 0; }
</style>
