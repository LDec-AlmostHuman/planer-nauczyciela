<script lang="ts">
	import { onMount } from 'svelte';
	import { loadFeatures, pupilBase, features } from '#lib/features.svelte.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { opensOnlyHere } from '#lib/pupil-class.ts';

	/**
	 * Phase 27 (the pilot teacher's test 3: "Link nie działa"): on a kit started the usual way the portal is
	 * open to this computer alone, so a link for the pupils cannot open on their phones. Said
	 * plainly, with the start file that does open it. Nothing is shown anywhere else.
	 */
	onMount(() => {
		loadFeatures();
	});
	const here = $derived(features.loaded && opensOnlyHere(pupilBase.url, location.hostname));
</script>

{#if here}
	<p class="notice warn" role="note"><strong>{t('pupils.localOnlyTitle')}</strong> {t('pupils.localOnlyHow')}</p>
{/if}
