<script lang="ts">
	import { onMount } from 'svelte';
	import { t } from '#lib/i18n/translations.ts';
	import { loadPupil, pupil, signOutPupil } from '#lib/pupil-session.svelte.ts';
	import PupilSignIn from './PupilSignIn.svelte';

	/**
	 * Phase 23 Stage 3, step A1 (the user, 2026-12-12: "sign-in on lessons is optional"): on a
	 * lesson page the class code alone still opens everything; a pupil who signs in with number
	 * and PIN gets the settings kept with their number.
	 */
	let { code }: { code: string } = $props();

	let busy = $state(false);

	async function signOut() {
		busy = true;
		await signOutPupil(code);
		busy = false;
	}

	onMount(() => {
		loadPupil(code);
	});
</script>

{#if pupil.loaded}
	{#if pupil.me}
		<div class="who">
			<strong>{t('homework.signedIn', { n: pupil.me.number })}</strong>
			<button type="button" class="btn secondary" disabled={busy} onclick={signOut}>{t('homework.signOut')}</button>
		</div>
	{:else}
		<details class="card lesson-sign-in">
			<summary>{t('adaptation.lessonSignIn')}</summary>
			<p class="muted">{t('adaptation.lessonSignInLead')}</p>
			<PupilSignIn {code} />
		</details>
	{/if}
{/if}

<style>
	.who { display: flex; gap: 0.75rem; align-items: center; justify-content: space-between; flex-wrap: wrap; }
	.lesson-sign-in p { margin: 0.5rem 0; }
	summary { cursor: pointer; font-weight: 600; }
</style>
