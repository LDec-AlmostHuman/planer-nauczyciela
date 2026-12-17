<script lang="ts">
	// The freshly created secret: shown once, with a copy button and a "won't be shown again" warning.
	import { t } from '#lib/i18n/translations.ts';

	let { name, secret }: { name: string; secret: string } = $props();
	let copyMsg = $state('');

	async function copy() {
		// navigator.clipboard is missing on plain-http origins, so any failure falls back to manual copy.
		try {
			await navigator.clipboard.writeText(secret);
			copyMsg = t('apikeys.copied');
		} catch {
			copyMsg = t('apikeys.copyFailed');
		}
	}
</script>

<div class="notice warn" role="status">
	<h2>{t('apikeys.secretTitle', { name })}</h2>
	<p><span class="code secret">{secret}</span></p>
	<p><strong>{t('apikeys.secretWarn')}</strong></p>
	<button type="button" class="btn" onclick={copy}>{t('apikeys.copy')}</button>
	{#if copyMsg}<span class="muted">{copyMsg}</span>{/if}
</div>

<style>
	.secret { word-break: break-all; user-select: all; }
</style>
