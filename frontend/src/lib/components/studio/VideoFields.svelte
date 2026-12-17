<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { todayIso, type VideoDraft } from '#lib/studio-media.ts';

	/**
	 * Phase 12 (CR-03): film details of a link - length, clip start/end ("m:ss") and the date its
	 * availability was checked. Plain fields (no form): it lives inside the wizard form.
	 */
	let { draft = $bindable(), id }: { draft: VideoDraft; id: string } = $props();
</script>

<div class="video">
	<div class="grid">
		<div class="field">
			<label for="{id}-dur">{t('studio.videoDuration')}</label>
			<input id="{id}-dur" bind:value={draft.duration} inputmode="numeric" placeholder="4:30" />
		</div>
		<div class="field">
			<label for="{id}-start">{t('studio.videoStart')}</label>
			<input id="{id}-start" bind:value={draft.start} inputmode="numeric" placeholder="1:10" />
		</div>
		<div class="field">
			<label for="{id}-end">{t('studio.videoEnd')}</label>
			<input id="{id}-end" bind:value={draft.end} inputmode="numeric" placeholder="2:40" />
		</div>
	</div>
	<div class="checked">
		<div class="field">
			<label for="{id}-checked">{t('studio.videoChecked')}</label>
			<input id="{id}-checked" type="date" bind:value={draft.checked_on} max={todayIso()} />
		</div>
		<button type="button" class="btn secondary" onclick={() => (draft.checked_on = todayIso())}>{t('studio.videoCheckedToday')}</button>
	</div>
	<p class="muted">{t('studio.videoTimeHint')} {t('studio.videoNote')}</p>
</div>

<style>
	.grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(150px, 1fr)); gap: 0 0.75rem; }
	.checked { display: flex; flex-wrap: wrap; gap: 0 0.75rem; align-items: flex-end; }
	.checked .field { flex: 1 1 200px; }
	.checked .btn { margin-bottom: 0.9rem; padding: 0.45rem 0.85rem; }
	p { margin: 0 0 0.75rem; }
</style>
