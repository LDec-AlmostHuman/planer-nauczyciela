<script lang="ts">
	// Phase 21 (2026-12-10): choose the assistant and give an API key - the teacher's own setting
	// or the school's default (same form, `scope`). The key is checked with the provider before it
	// is kept, then stored encrypted; only its last four characters are shown again.
	import { checkKey, clearAi, DEFAULT_MODEL, KEYS_URL, saveAi, type AiSettings, type AiShown, type ProviderId, type Scope } from '#lib/ai.ts';
	import { ApiError } from '#lib/api.ts';
	import { errorText } from '#lib/errors.ts';
	import { t, type TKey } from '#lib/i18n/translations.ts';

	let {
		scope,
		current,
		settings,
		onchange
	}: { scope: Scope; current: AiShown | null; settings: AiSettings; onchange: () => void } = $props();

	const cloudKit = $derived(settings.kit && settings.kit_ai === 'cloud');
	// Phase 22: a kit started for the teacher's own chat has no local model either.
	const chatKit = $derived(settings.kit && settings.kit_ai === 'chat');
	// svelte-ignore state_referenced_locally
	let provider = $state<ProviderId>(current?.provider ?? (cloudKit ? 'anthropic' : chatKit ? 'chat' : 'local'));
	// svelte-ignore state_referenced_locally
	let model = $state(current?.model ?? '');
	let key = $state('');
	let changingKey = $state(false);
	let models = $state<string[]>([]);
	let busy = $state<'' | 'check' | 'save'>('');
	let message = $state<{ kind: 'ok' | 'warn' | 'error'; text: string } | null>(null);

	const cloud = $derived(provider === 'anthropic' || provider === 'openai');
	const storedKey = $derived(current && current.provider === provider && current.key_hint ? current.key_hint : '');
	const askKey = $derived(cloud && (!storedKey || changingKey));

	function name(id: ProviderId): string {
		if (id === 'local') return t(settings.kit ? 'ai.provider_local_kit' : 'ai.provider_local_hosted');
		return t(`ai.provider_${id}` as TKey);
	}
	function desc(id: ProviderId): string {
		if (id === 'local') return t(settings.kit ? 'ai.desc_local_kit' : 'ai.desc_local_hosted');
		return t(`ai.desc_${id}` as TKey);
	}
	function selectable(id: ProviderId, active: boolean): boolean {
		return active && !(id === 'local' && (cloudKit || chatKit));
	}

	function pick(id: ProviderId) {
		if (provider === id) return;
		provider = id;
		model = current?.provider === id ? current.model : '';
		models = [];
		key = '';
		changingKey = false;
		message = null;
	}

	async function check() {
		busy = 'check';
		message = null;
		try {
			const r = await checkKey(provider, askKey ? key.trim() : undefined);
			if (r.ok) {
				models = r.models ?? [];
				message = { kind: 'ok', text: t('ai.checkOk') };
			} else {
				message = { kind: 'error', text: errorText(new ApiError(0, r.error ?? 'internal')) };
			}
		} catch (e) {
			message = { kind: 'error', text: errorText(e) };
		} finally {
			busy = '';
		}
	}

	async function save() {
		busy = 'save';
		message = null;
		try {
			const body = { provider, model: cloud ? model : '', ...(askKey && key.trim() ? { key: key.trim() } : {}) };
			const r = await saveAi(scope, body);
			message = r.warning
				? { kind: 'warn', text: t('ai.savedWarn', { reason: errorText(new ApiError(0, r.warning)) }) }
				: { kind: 'ok', text: t('ai.saved') };
			key = '';
			changingKey = false;
			onchange();
		} catch (e) {
			message = { kind: 'error', text: errorText(e) };
		} finally {
			busy = '';
		}
	}

	async function reset() {
		busy = 'save';
		message = null;
		try {
			await clearAi(scope);
			onchange();
		} catch (e) {
			message = { kind: 'error', text: errorText(e) };
		} finally {
			busy = '';
		}
	}
</script>

<fieldset class="choices">
	<legend class="sr">{t('ai.title')}</legend>
	{#each settings.providers as p (p.id)}
		<label class="choice" class:on={provider === p.id} class:off={!selectable(p.id, p.active)}>
			<input type="radio" name="provider-{scope}" value={p.id} checked={provider === p.id} disabled={!selectable(p.id, p.active)} onchange={() => pick(p.id)} />
			<span>
				<strong>{name(p.id)}</strong>
				{#if !p.active}<span class="badge">{t('ai.soon')}</span>{/if}
				<span class="muted small">{desc(p.id)}</span>
			</span>
		</label>
	{/each}
</fieldset>

{#if cloud}
	<details class="how">
		<summary>{t('ai.howToGetKey')}</summary>
		<ol>
			{#each ['1', '2', '3'] as n (n)}
				<li>{t(`ai.how${provider === 'anthropic' ? 'Anthropic' : 'Openai'}${n}` as TKey)}</li>
			{/each}
		</ol>
		<a href={KEYS_URL[provider]} target="_blank" rel="noopener noreferrer">{t('ai.openKeys')}</a>
	</details>

	{#if storedKey && !changingKey}
		<p class="keyline">
			<span>{t('ai.keySaved', { hint: storedKey })}</span>
			<button type="button" class="btn secondary" onclick={() => (changingKey = true)}>{t('ai.keyChange')}</button>
		</p>
	{:else}
		<label class="field">
			<span>{t('ai.keyLabel')}</span>
			<input type="password" autocomplete="off" spellcheck="false" placeholder={t('ai.keyPlaceholder')} bind:value={key} />
			<span class="muted small">{t('ai.keyHidden')}</span>
		</label>
	{/if}

	<label class="field">
		<span>{t('ai.modelLabel')}</span>
		<select bind:value={model}>
			<option value="">{t('ai.modelDefault', { model: DEFAULT_MODEL[provider] })}</option>
			{#if model && !models.includes(model)}<option value={model}>{model}</option>{/if}
			{#each models as m (m)}<option value={m}>{m}</option>{/each}
		</select>
		{#if models.length === 0}<span class="muted small">{t('ai.modelHint')}</span>{/if}
	</label>
{/if}

{#if message}
	<p class="notice {message.kind === 'ok' ? 'ok' : message.kind === 'warn' ? 'warn' : 'error'}" role="status">{message.text}</p>
{/if}

<div class="actions">
	{#if cloud}
		<button type="button" class="btn secondary" disabled={busy !== '' || (askKey && !key.trim())} onclick={check}>
			{busy === 'check' ? t('ai.checking') : t('ai.check')}
		</button>
	{/if}
	<button type="button" class="btn" disabled={busy !== '' || (askKey && !key.trim()) || (cloud && !settings.keys_storable)} onclick={save}>
		{busy === 'save' ? t('ai.saving') : t('ai.save')}
	</button>
	{#if current}
		<button type="button" class="btn secondary" disabled={busy !== ''} onclick={reset}>
			{scope === 'own' ? t('ai.useSchool') : t('ai.schoolReset')}
		</button>
	{/if}
</div>

<style>
	.choices { border: 0; padding: 0; margin: 0; display: grid; gap: 0.5rem; }
	.sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0 0 0 0); }
	.choice { display: flex; gap: 0.6rem; align-items: flex-start; padding: 0.6rem 0.75rem; border: 1px solid var(--border); border-radius: 8px; cursor: pointer; }
	.choice.on { border-color: var(--accent); background: var(--accent-soft); }
	.choice.off { opacity: 0.55; cursor: not-allowed; }
	.choice > span { display: flex; flex-direction: column; gap: 0.15rem; }
	.choice input { margin-top: 0.25rem; }
	.small { font-size: 0.88rem; }
	.how { margin: 0.25rem 0; }
	.how ol { margin: 0.4rem 0; padding-left: 1.3rem; }
	.keyline { display: flex; align-items: center; gap: 0.75rem; flex-wrap: wrap; margin: 0; }
	.actions { display: flex; gap: 0.6rem; flex-wrap: wrap; }
</style>
