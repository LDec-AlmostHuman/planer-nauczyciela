<script lang="ts">
	// School admin: API keys for school systems (create, list, revoke) and how to connect them.
	import { onMount } from 'svelte';
	import { api, ApiError } from '#lib/api.ts';
	import ApiKeyHowTo from '#lib/components/apikeys/ApiKeyHowTo.svelte';
	import ApiKeySecret from '#lib/components/apikeys/ApiKeySecret.svelte';
	import LockedNotice from '#lib/components/LockedNotice.svelte';
	import { errorText } from '#lib/errors.ts';
	import { fmtStamp, t } from '#lib/i18n/translations.ts';
	import { session } from '#lib/session.svelte.ts';
	import type { ApiKey } from '#lib/types.ts';

	let keys = $state<ApiKey[]>([]);
	let loaded = $state(false);
	let locked = $state(false);
	let name = $state('');
	let error = $state('');
	let listError = $state('');
	let created = $state<{ name: string; secret: string } | null>(null);
	let busy = $state(false);

	/** A 423 switches the page to the locked view; anything else becomes a message. */
	function fail(e: unknown): string {
		if (e instanceof ApiError && e.status === 423) locked = true;
		return errorText(e);
	}

	async function load() {
		listError = '';
		try {
			keys = await api<ApiKey[]>('GET', '/api/admin/api-keys');
			loaded = true;
		} catch (e) {
			listError = fail(e);
		}
	}

	onMount(load);

	async function create(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		error = '';
		created = null;
		try {
			const r = await api<{ key: ApiKey; secret: string }>('POST', '/api/admin/api-keys', {
				name: name.trim()
			});
			created = { name: r.key.name, secret: r.secret };
			name = '';
			await load();
		} catch (err) {
			error = fail(err);
		} finally {
			busy = false;
		}
	}

	async function revoke(k: ApiKey) {
		if (!confirm(t('apikeys.confirmRevoke', { name: k.name }))) return;
		busy = true;
		listError = '';
		try {
			await api('DELETE', `/api/admin/api-keys/${k.id}`);
			await load();
		} catch (e) {
			listError = fail(e);
		} finally {
			busy = false;
		}
	}
</script>

<h1>{t('apikeys.title')}</h1>

{#if locked && session.me?.licence}
	<LockedNotice licence={session.me.licence} isAdmin={true} />
{:else}
	<p class="lead">{t('apikeys.lead')}</p>

	<section class="card">
		<h2>{t('apikeys.createTitle')}</h2>
		<form onsubmit={create} class="grid">
			<div class="field">
				<label for="key-name">{t('apikeys.nameLabel')}</label>
				<input id="key-name" bind:value={name} placeholder={t('apikeys.namePlaceholder')} required />
			</div>
			<div class="actions"><button class="btn" disabled={busy}>{t('apikeys.createButton')}</button></div>
		</form>
		{#if error}<div class="notice error">{error}</div>{/if}
		{#if created}
			{#key created.secret}
				<ApiKeySecret name={created.name} secret={created.secret} />
			{/key}
		{/if}
	</section>

	<section class="card">
		<h2>{t('apikeys.listTitle')}</h2>
		{#if listError}<div class="notice error">{listError}</div>{/if}
		{#if loaded && keys.length === 0}
			<p class="muted">{t('apikeys.empty')}</p>
		{:else}
			<ul class="list">
				{#each keys as k (k.id)}
					<li>
						<span>{k.name} <span class="code">{k.prefix}…</span></span>
						<span class="muted">
							{t('apikeys.createdAt', { date: fmtStamp(k.created_at) })} -
							{t('apikeys.lastUsed', {
								date: k.last_used_at ? fmtStamp(k.last_used_at) : t('apikeys.never')
							})}
						</span>
						{#if k.revoked_at}
							<span class="muted">{t('apikeys.revokedAt', { date: fmtStamp(k.revoked_at) })}</span>
						{:else}
							<span class="muted">{t('apikeys.active')}</span>
							<button type="button" class="btn secondary" onclick={() => revoke(k)} disabled={busy}>
								{t('apikeys.revoke')}
							</button>
						{/if}
					</li>
				{/each}
			</ul>
		{/if}
	</section>

	<ApiKeyHowTo />
{/if}

<style>
	.grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 0 1rem; align-items: end; }
	.actions { margin-bottom: 0.9rem; }
</style>
