<script lang="ts">
	import { to } from '#lib/paths.ts';
	import { goto } from '$app/navigation';
	import { api } from '#lib/api.ts';
	import { errorText } from '#lib/errors.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { loadMe } from '#lib/session.svelte.ts';

	let current = $state('');
	let next = $state('');
	let error = $state('');
	let busy = $state(false);

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		error = '';
		try {
			await api('POST', '/api/auth/password', { current, new: next });
			await loadMe();
			goto(to('/'));
		} catch (err) {
			error = errorText(err);
		} finally {
			busy = false;
		}
	}
</script>

<section class="card narrow center">
	<h1>{t('auth.changeTitle')}</h1>
	<p class="lead">{t('auth.changeLead')}</p>
	<form onsubmit={submit}>
		<div class="field">
			<label for="current">{t('auth.currentPassword')}</label>
			<input id="current" type="password" autocomplete="current-password" bind:value={current} required />
		</div>
		<div class="field">
			<label for="next">{t('auth.newPassword')}</label>
			<input id="next" type="password" autocomplete="new-password" minlength="10" bind:value={next} required />
		</div>
		{#if error}<div class="notice error">{error}</div>{/if}
		<button class="btn" disabled={busy}>{t('auth.changeButton')}</button>
	</form>
</section>

<style>
	.center { margin: 2rem auto 0; width: 100%; }
</style>
