<script lang="ts">
	import { to } from '#lib/paths.ts';
	import { t } from '#lib/i18n/translations.ts';
	import type { LicenceView } from '#lib/types.ts';

	let { licence, isAdmin }: { licence: LicenceView; isAdmin: boolean } = $props();
</script>

<div class="notice locked" role="alert">
	<h2>{t('licence.lockedTitle')}</h2>
	{#if licence.clock_tampered}
		<p>{t('licence.clockTampered')}</p>
	{:else}
		<p>{t('licence.lockedBody')}</p>
	{/if}
	{#if isAdmin}
		<p>{t('licence.lockedAdmin')}</p>
		<a class="btn" href={to('/admin/licence')}>{t('licence.installTitle')}</a>
	{/if}
</div>

<style>
	.locked { padding: 1.25rem 1.5rem; }
</style>
