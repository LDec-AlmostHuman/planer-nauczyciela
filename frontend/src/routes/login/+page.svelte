<script lang="ts">
	import { to } from '#lib/paths.ts';
	import { goto } from '$app/navigation';
	import { api } from '#lib/api.ts';
	import { errorText } from '#lib/errors.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { loadMe } from '#lib/session.svelte.ts';
	import DemoAccounts from '#lib/components/DemoAccounts.svelte';

	let email = $state('');
	let password = $state('');
	let error = $state('');
	let busy = $state(false);

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		error = '';
		try {
			await api('POST', '/api/auth/login', { email, password });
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
	<h1>{t('auth.loginTitle')}</h1>
	<p class="lead">{t('auth.loginLead')}</p>
	<form onsubmit={submit}>
		<div class="field">
			<label for="email">{t('auth.email')}</label>
			<input id="email" type="email" autocomplete="username" bind:value={email} required />
		</div>
		<div class="field">
			<label for="password">{t('auth.password')}</label>
			<input id="password" type="password" autocomplete="current-password" bind:value={password} required />
		</div>
		{#if error}<div class="notice error">{error}</div>{/if}
		<button class="btn wide" disabled={busy}>{t('auth.loginButton')}</button>
	</form>
	<DemoAccounts
		onpick={(e, p) => {
			email = e;
			password = p;
		}}
	/>
</section>

<style>
	.center { margin: 2rem auto 0; width: 100%; }
	.wide { width: 100%; margin-top: 0.5rem; }
</style>
