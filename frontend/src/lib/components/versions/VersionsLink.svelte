<script lang="ts">
	import { t, type TKey } from '#lib/i18n/translations.ts';
	import { to } from '#lib/paths.ts';
	import { countParts, type VersionCounts } from '#lib/versions.ts';

	/**
	 * Phase 23 Stage 3, step A3: how the pupils' versions of a shared lesson stand, with the way to
	 * the list - in the studio's "Moduł ucznia" and in the class's list of shared lessons. Nothing
	 * when no pupil's needs ask for a version.
	 */
	let { counts, design }: { counts: VersionCounts; design: string } = $props();

	const text = $derived(
		countParts(counts)
			.map(([k, n]) => t(`versions.count${k}` as TKey, { n }))
			.join(' · ')
	);
</script>

{#if counts.pupils}
	<p class="versions" class:waits={counts.ready > 0}>
		<a href={to(`/studio/${design}/wersje`)}>{t('versions.open')}</a>
		<span class="muted">{text}</span>
	</p>
{/if}

<style>
	.versions { margin: 0; display: flex; gap: 0.25rem 0.6rem; flex-wrap: wrap; align-items: baseline; }
	.waits a { font-weight: 600; }
</style>
