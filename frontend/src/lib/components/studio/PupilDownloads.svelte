<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { downloadPupilPage, pupilMaterials } from '#lib/pupil-download.ts';
	import type { Design } from '#lib/studio-types.ts';

	/**
	 * Phase 22 (D1, the link to the pupils' module of Phase 23): the pupils' materials of a ready
	 * pack as one offline page - without the scenario, the answer key, the quiz and the test - and
	 * the adapted version as a page of its own.
	 */
	let { design }: { design: Design } = $props();
	const pack = $derived(pupilMaterials(design, false));
	const adapted = $derived(pupilMaterials(design, true));
</script>

{#if pack.length || adapted.length}
	<div class="pupils">
		<h3>{t('studio.pupilTitle')}</h3>
		<div class="actions">
			{#if pack.length}
				<button type="button" class="btn secondary" onclick={() => downloadPupilPage(design, false)}>{t('studio.pupilDownload')}</button>
			{/if}
			{#if adapted.length}
				<button type="button" class="btn secondary" onclick={() => downloadPupilPage(design, true)}>
					{t('studio.pupilDownloadAdapted')}
				</button>
			{/if}
		</div>
		<small class="muted">{t('studio.pupilHint')}</small>
	</div>
{/if}

<style>
	.pupils { display: grid; gap: 0.4rem; margin-top: 0.5rem; padding-top: 0.75rem; border-top: 1px solid var(--border); }
	h3 { margin: 0; font-size: 1rem; }
	.actions { display: flex; gap: 0.75rem; flex-wrap: wrap; }
</style>
