<script lang="ts">
	// Phase 21 (2026-12-10): a kit started for Claude / ChatGPT has no model of its own - until a
	// teacher or the school enters an API key, no lesson can be written. Said on every page (except
	// "Asystent AI" itself), with the way there, instead of a job failing later.
	import { page } from '$app/state';
	import { getAi } from '#lib/ai.ts';
	import { STATIC_DEMO } from '#lib/demo.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { routePath, to } from '#lib/paths.ts';
	import { session } from '#lib/session.svelte.ts';

	let missing = $state(false);
	const here = $derived(routePath(page.url.pathname));

	// Checked again on every page change: a key entered on "Asystent AI" hides it at once.
	$effect(() => {
		void here;
		if (STATIC_DEMO || !session.me?.user.school_id) return;
		getAi()
			.then((s) => (missing = s.kit && s.kit_ai === 'cloud' && s.effective === 'local'))
			.catch(() => (missing = false));
	});
</script>

{#if missing && here !== '/asystent'}
	<div class="notice warn" role="status">
		{t('ai.keyMissingBanner')}
		<a href={to('/asystent')}>{t('ai.keyMissingLink')}</a>
	</div>
{/if}
