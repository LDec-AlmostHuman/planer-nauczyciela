<script lang="ts">
	// Phase 21 (2026-12-10): "Asystent AI" - who writes the lessons. A teacher may use their own
	// Claude / ChatGPT API key; the school administrator sets the school's default. The user asked
	// for the message about the API to say very clearly that an API key is not a subscription and
	// that it is paid extra - it stands above the forms, always visible.
	import { onMount } from 'svelte';
	import { getAi, type AiSettings, type ProviderId } from '#lib/ai.ts';
	import AiForm from '#lib/components/ai/AiForm.svelte';
	import { costSettings } from '#lib/cost.svelte.ts';
	import { errorText } from '#lib/errors.ts';
	import { t, type TKey } from '#lib/i18n/translations.ts';

	let settings = $state<AiSettings | null>(null);
	let error = $state('');
	// Re-mounts the forms after a save, so they start from the stored setting.
	let version = $state(0);

	async function load() {
		try {
			settings = await getAi();
			// Phase 22 (B7): the cost tick follows the new assistant at once.
			costSettings(settings);
			version += 1;
		} catch (e) {
			error = errorText(e);
		}
	}
	onMount(load);

	function name(id: ProviderId): string {
		if (id === 'local') return t(settings?.kit ? 'ai.provider_local_kit' : 'ai.provider_local_hosted');
		return t(`ai.provider_${id}` as TKey);
	}
	const source = $derived(
		settings?.own ? t('ai.fromOwn') : settings?.school ? t('ai.fromSchool') : t('ai.fromDefault')
	);
</script>

<h1>{t('ai.title')}</h1>
<p class="muted">{t('ai.lead')}</p>

{#if error}
	<div class="notice error">{error}</div>
{:else if !settings}
	<p class="muted">{t('common.loading')}</p>
{:else}
	{#if settings.key_missing}
		<p class="notice warn"><strong>{t('ai.nowNobody')}</strong></p>
	{:else}
		<p class="now"><strong>{t('ai.nowUses', { name: name(settings.effective) })}</strong> <span class="muted">({source})</span></p>
	{/if}

	<section class="notice warn" aria-labelledby="not-subscription">
		<h2 id="not-subscription">{t('ai.keyNotSubscriptionTitle')}</h2>
		<p>{t('ai.keyNotSubscription1')}</p>
		<p>{t('ai.keyNotSubscription2')}</p>
		<p>{t('ai.keyNotSubscription3')}</p>
		<p class="muted">{t('ai.usNotice')}</p>
	</section>

	{#if settings.kit}
		<p class="muted">
			{settings.kit_ai === 'cloud' ? t('ai.kitCloudNoLocal') : settings.kit_ai === 'chat' ? t('ai.kitChatNoLocal') : t('ai.kitLocalOnly')}
		</p>
	{/if}
	{#if !settings.keys_storable}
		<div class="notice warn">{t('ai.storageOff')}</div>
	{/if}

	{#key version}
		<section class="card stack">
			<h2>{t('ai.ownTitle')}</h2>
			<p class="muted">{t('ai.ownLead')}</p>
			<AiForm scope="own" current={settings.own} {settings} onchange={load} />
		</section>

		{#if settings.can_edit_school}
			<section class="card stack">
				<h2>{t('ai.schoolTitle')}</h2>
				<p class="muted">{t('ai.schoolLead')}</p>
				{#if !settings.school}
					<p class="muted">{t('ai.schoolNone', { name: name('local') })}</p>
				{/if}
				<AiForm scope="school" current={settings.school} {settings} onchange={load} />
			</section>
		{/if}
	{/key}
{/if}

<style>
	h2 { margin: 0 0 0.4rem; font-size: 1.1rem; }
	.now { margin: 0.25rem 0 0.75rem; }
	section.notice p { margin: 0.35rem 0; }
	section.card { margin-top: 1rem; }
</style>
