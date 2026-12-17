<script lang="ts">
	import { errorText } from '#lib/errors.ts';
	import { t, type TKey } from '#lib/i18n/translations.ts';
	import { session } from '#lib/session.svelte.ts';
	import { UI_LEVELS } from '#lib/studio-level.ts';
	import type { UiLevel } from '#lib/types.ts';
	import { setUiLevel } from '#lib/ui-level.ts';

	/** Phase 21 (the pilot teacher: "Prostota - tylko niezbędne funkcje"): how much of the studio this user sees.
	 * Applies at once; a failed save puts the previous level back and says why. */
	const NAMES: Record<UiLevel, TKey> = { simple: 'level.simple', standard: 'level.standard', advanced: 'level.advanced' };
	let failed = $state('');

	async function change(e: Event) {
		failed = '';
		try {
			await setUiLevel((e.currentTarget as HTMLSelectElement).value as UiLevel);
		} catch (err) {
			failed = errorText(err);
		}
	}
</script>

{#if session.me}
	<label class="level" title={t('level.hint')}>
		<span class="muted">{t('level.label')}</span>
		<select value={session.me.user.ui_level ?? 'simple'} onchange={change} aria-label={t('level.label')}>
			{#each UI_LEVELS as l (l)}<option value={l}>{t(NAMES[l])}</option>{/each}
		</select>
	</label>
	{#if failed}<span class="err" role="alert">{failed}</span>{/if}
{/if}

<style>
	.level { display: flex; align-items: center; gap: 0.4rem; margin: 0; white-space: nowrap; }
	.level select { width: auto; padding: 0.25rem 0.5rem; font-size: 0.9rem; }
	.err { color: var(--danger); font-size: 0.85rem; }
	/* Phones: the header row is short - the select alone (its title explains it). */
	@media (max-width: 600px) {
		.level span { display: none; }
	}
</style>
